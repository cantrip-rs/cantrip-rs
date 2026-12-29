//! Support (CR 701.41): "support N" on an instant or sorcery spell is "put a +1/+1 counter on each of up to N target creatures" (CR
//! 701.41a). The Crowd Goes Wild prints it. On a permanent it is "... each of up to N other target creatures" (CR 701.41a): Blitzball
//! Stadium prints it as its enters ability.
//!
//! | Oracle text | Written as |
//! | --- | --- |
//! | "Support N." of a spell with no other target | `spell(&[targets::CREATURE.between(0, N)], support::support)` (Lead by Example) |
//! | "Support X." of a spell | `support::X_TARGETS` among its targets, and `support::support(g, item)?` where the text says it |
//! | "Support N." of a spell that has other targets | `CREATURE.between(0, N)` among its targets, and `support::support_targets_of(g, item, spec)` |
//! | "When this [permanent] enters, support X." | `support::enters_support_x(text)` among its abilities |
//! | "When this [permanent] enters, support N." | `support::enters_support::<N>(text)` among its abilities (Together Forever) |

use cantrip_api::*;

use crate::{targets, triggers};

/// The targets of "support X" on a spell (CR 701.41a, 115.1): up to X target creatures, whoever controls them, X as announced.
pub const X_TARGETS: TargetSpec = targets::CREATURE.between(0, TargetSpec::COUNTED);

/// The targets of "support X" on a permanent (CR 701.41a, 115.1): up to X target creatures other than that permanent.
const X_OTHER_TARGETS: &[TargetSpec] = &[targets::OTHER_CREATURE.between(0, TargetSpec::COUNTED)];

/// "Support N" (CR 701.41a): a +1/+1 counter on each of its targets still legal as it resolves (CR 608.2b), put on together, for a
/// spell or ability whose only targets are those supported.
pub fn support(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::effects::plus_one_counter_on_each_target(g, item)
}

/// `support` for a spell or ability with other targets too: those supported are the targets of its `spec`th `TargetSpec` alone. A card
/// finds its other targets before it calls this, since every target is judged once, as the resolution begins (CR 608.2b). Press into
/// Service prints it.
pub fn support_targets_of(g: &mut dyn Game, item: &StackItem, spec: usize) {
    let supported: Vec<(ObjectId, CounterKind, i32)> = g
        .state()
        .spec_targets(item, spec)
        .filter_map(|slot| targets::object(g, item, slot))
        .map(|creature| (creature, CounterKind::PlusOne, 1))
        .collect();
    g.add_counters_together(&supported);
}

/// X as the permanent was cast (CR 107.3m): the permanent keeps the value, 0 for one that was not cast.
fn x_it_was_cast_with(q: &dyn Query, asker: &Asker) -> u32 {
    q.obj(asker.source).x
}

/// The targets of "support N" on a permanent (CR 701.41a, 115.1): up to `N` target creatures other than that permanent.
struct OtherTargets<const N: u32>;

impl<const N: u32> OtherTargets<N> {
    const UP_TO: &'static [TargetSpec] = &[targets::OTHER_CREATURE.between(0, N)];
}

/// "When this [permanent] enters, support N" (CR 701.41a, 603.3d): the targets, whoever controls them, chosen as the ability goes
/// on the stack. Together Forever prints it.
pub const fn enters_support<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(triggers::THIS_ENTERS, support, text).targets(OtherTargets::<N>::UP_TO)
}

/// "When this [permanent] enters, support X" (CR 701.41a, 107.3m, 603.3d): the targets are chosen as the ability goes on the stack,
/// X being the value the permanent was cast with.
pub const fn enters_support_x(text: &'static str) -> AbilityDef {
    triggered(triggers::THIS_ENTERS, support, text).targets(X_OTHER_TARGETS).counted_by(x_it_was_cast_with)
}
