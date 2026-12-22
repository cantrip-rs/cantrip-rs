use cantrip_api::*;
use cantrip_oracle as oracle;

/// "[What] your opponents [cast or activate] that target a Merfolk you control cost {2} more" (CR 601.2f, 602.2b): {2} once, however
/// many Merfolk are among the targets, for an opponent of Kopala's controller. A Merfolk you control is any permanent of the type,
/// Kopala included, the type read through her words (CR 612.2); a Merfolk spell or card is not one (CR 109.2).
fn two_more_if_an_opponent_targets_your_merfolk(q: &dyn Query, source: ObjectId, player: PlayerId, targets: &[Target]) -> CostDelta {
    let you = q.controller(source);
    let merfolk = q.words(source).subtype(Subtype::Merfolk);
    let your_merfolk = |id: ObjectId| q.is_on_battlefield(id) && q.controller(id) == you && q.chars(id).has_subtype(merfolk);
    if q.state().opponents(you).any(|p| p == player) && targets.iter().filter_map(|t| t.object()).any(your_merfolk) {
        CostDelta::more(2)
    } else {
        CostDelta::NONE
    }
}

/// "Spells your opponents cast that target a Merfolk you control cost {2} more to cast."
fn spells_cost_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    two_more_if_an_opponent_targets_your_merfolk(q, source, player, targets)
}

/// "Abilities your opponents activate that target a Merfolk you control cost {2} more to activate." An ability of a player's own, no
/// permanent's, is one they activate too.
fn abilities_cost_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let (Costed::Ability(..) | Costed::PlayerAbility(..)) = costed else { return CostDelta::NONE };
    two_more_if_an_opponent_targets_your_merfolk(q, source, player, targets)
}

pub static CARD: CardDef = CardDef { cost_changes: &[spells_cost_more, abilities_cost_more], ..oracle::KOPALA_WARDEN_OF_WAVES };
