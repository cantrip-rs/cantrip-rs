//! Support (CR 701.41): "support N" on an instant or sorcery spell is "put a +1/+1 counter on each of up to N target creatures" (CR
//! 701.41a). The Crowd Goes Wild prints it.
//!
//! | Oracle text | Written as |
//! | --- | --- |
//! | "Support X." of a spell | `support::X_TARGETS` among its targets, and `support::support(g, item)?` where the text says it |

use cantrip_api::*;

use crate::targets;

/// The targets of "support X" on a spell (CR 701.41a, 115.1): up to X target creatures, whoever controls them, X as announced.
pub const X_TARGETS: TargetSpec = targets::CREATURE.between(0, TargetSpec::COUNTED);

/// "Support N" (CR 701.41a): a +1/+1 counter on each of its targets still legal as it resolves (CR 608.2b), put on together, for a
/// spell or ability whose only targets are those supported.
pub fn support(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::effects::plus_one_counter_on_each_target(g, item)
}
