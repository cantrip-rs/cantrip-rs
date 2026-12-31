//! Emerge [cost] and emerge from [quality] [cost] (CR 702.119a-b): "You may cast this spell by paying [cost] and sacrificing a
//! creature [a [quality] permanent] rather than paying its mana cost", and "If you chose to pay this spell's emerge cost, its total
//! cost is reduced by an amount of generic mana equal to the sacrificed creature's [permanent's] mana value". Crabomination
//! prints emerge from artifact.
//!
//! A card with emerge lists `way(mana, filter, text)` among its `ways`. The sacrifice is a part of the way's cost
//! (`EMERGE`) that takes something off the total (`PayRule::less`), which the core pays by the rules for costs: the permanent is
//! chosen as the emerge cost is chosen (CR 702.119c, 601.2b), its mana value read as the total cost is determined (CR 601.2f), and
//! it is sacrificed as the total cost is paid (CR 601.2h). One sacrificed for mana meanwhile, or no longer what the part takes,
//! leaves the cost unpaid, and the cast is taken back (CR 734.1). Adipose Offspring asks for the way by its `WayKind::Emerge`.

use cantrip_api::pay::{chosen, Less, PayParts, PayRule};
use cantrip_api::*;

/// Emerge's sacrifice (CR 702.119a): `chosen::SACRIFICE` of one permanent that passes the part's filter, the total coming down
/// by its mana value in generic mana (never colored mana, CR 118.7a). What a ban forbids to sacrifice is no choice (the core's,
/// from `does`: Yasharn, Implacable Earth).
pub static EMERGE: PayRule = PayRule {
    less: Some(Less { by: |q, _, sacrificed| sacrificed.iter().map(|&id| q.mana_value(id)).sum(), fixed: true }),
    ..chosen::SACRIFICE
};

/// The alternative cost of emerge (CR 702.119a-b, 118.9), from the hand: `mana`, and a permanent that passes `filter`
/// sacrificed for it (`EMERGE`): "Emerge {5}{B}{B}" is `way(mana("{5}{B}{B}"), filters::creature, "Emerge {5}{B}{B}")`, "Emerge from
/// artifact" `filters::artifact`. `text` is the keyword as printed.
pub const fn way(mana: ManaCost, filter: ObjectFilter, text: &'static str) -> WayDef {
    cantrip_api::way(cost_of(mana, filter), ZoneKind::Hand, text).kind(WayKind::Emerge)
}

const fn cost_of(mana: ManaCost, filter: ObjectFilter) -> Cost {
    Cost { mana, parts: PayParts::one_filtered(&EMERGE, 1, filter), ..Cost::NONE }
}

/// Emerge a permanent gives to spells, its cost "equal to its mana cost" (CR 702.119a, 118.9, 604): "each creature spell you cast has
/// emerge" (Herigast, Erupting Nullkite), "each sea monster spell you cast has emerge" (Xeketh, Revenist Faithful). `applies` says
/// which spells have it, of the spell itself and no zone (`SpellAlternative::applies`): it stands beside every cast its caster may make
/// for the mana cost, from any zone, and beside an emerge cost of the spell's own, one of them to choose. The cost is the caster's
/// from the moment it is chosen, so what gives it may itself be the creature sacrificed. `text` is what the menu calls it.
pub const fn granted(applies: fn(&dyn Query, &Asker, ObjectId, PlayerId) -> bool, text: &'static str) -> SpellAlternative {
    SpellAlternative {
        text,
        applies,
        cost: InsteadOfManaCost::ItsManaCost(cost_of(ManaCost::ZERO, crate::targets::filters::creature)),
        kind: WayKind::Emerge,
        ..SpellAlternative::PLAIN
    }
}
