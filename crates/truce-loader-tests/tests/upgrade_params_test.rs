//! A plugin converts the parameter values that its earlier version stored
//! before a restore applies them. A plugin without the hook restores every
//! value as it was stored, and ignores an id it doesn't have.

use std::sync::Arc;

use truce::prelude::{Editor, PluginContext};
use truce_core::buffer::AudioBuffer;
use truce_core::editor::RawWindowHandle;
use truce_core::events::EventList;
use truce_core::process::{ProcessContext, ProcessStatus};
use truce_core::state::{DeserializedState, apply_params, with_upgraded_params};
use truce_derive::Params;
use truce_gui::PluginLogic;
use truce_loader::static_shell::StaticShell;
use truce_params::{FloatParam, Params};

#[derive(Params)]
struct GainParams {
    #[param(id = 2, name = "Gain", range = "linear(0, 1)", default = 1.0)]
    gain: FloatParam,
}

macro_rules! gain_plugin {
    ($name:ident $(, $upgrade:item)?) => {
        struct $name;

        impl PluginLogic for $name {
            type Params = GainParams;
            type DspState = ();

            fn process(
                _state: &mut (),
                _params: &GainParams,
                _buffer: &mut AudioBuffer,
                _events: &EventList,
                _ctx: &mut ProcessContext,
            ) -> ProcessStatus {
                ProcessStatus::Normal
            }

            $($upgrade)?

            fn editor(_params: Arc<GainParams>) -> Box<dyn Editor> {
                Box::new(NoEditor)
            }
        }
    };
}

// Version 1 stored the gain in percent, as id 1.
gain_plugin!(
    Upgrading,
    fn upgrade_params(params: &mut Vec<(u32, f64)>) {
        for (id, value) in params {
            if *id == 1 {
                (*id, *value) = (2, *value / 100.0);
            }
        }
    }
);

gain_plugin!(Plain);

struct NoEditor;
impl Editor for NoEditor {
    fn size(&self) -> (u32, u32) {
        (0, 0)
    }
    fn open(&mut self, _: RawWindowHandle, _: PluginContext) {}
    fn close(&mut self) {}
    fn idle(&mut self, _dt: std::time::Duration) {}
}

/// The gain after a restore of one stored value.
fn restored<L>(stored: (u32, f64)) -> f64
where
    L: PluginLogic<Params = GainParams, DspState = ()>,
{
    let state = with_upgraded_params::<StaticShell<GainParams, L>>(DeserializedState {
        params: vec![stored],
        extra: None,
        persist: Vec::new(),
    });
    let params = GainParams::new();
    apply_params(&params, &state);
    params.get_plain(2).expect("the gain exists")
}

#[test]
#[allow(clippy::float_cmp)]
fn an_earlier_value_is_converted_and_a_current_one_is_kept() {
    assert_eq!(restored::<Upgrading>((1, 25.0)), 0.25);
    assert_eq!(restored::<Upgrading>((2, 0.75)), 0.75);
}

#[test]
#[allow(clippy::float_cmp)]
fn a_plugin_without_the_hook_restores_what_was_stored() {
    assert_eq!(restored::<Plain>((2, 0.75)), 0.75);
    assert_eq!(restored::<Plain>((1, 25.0)), 1.0);
}
