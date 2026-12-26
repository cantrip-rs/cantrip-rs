use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "A Merfolk": the type read through Kopala's words (CR 612.2).
fn is_a_merfolk(q: &dyn Query, source: ObjectId, chars: &Chars) -> bool {
    chars.has_subtype(q.words(source).subtype(Subtype::Merfolk))
}

/// "Spells your opponents cast that target a Merfolk you control cost {2} more to cast."
fn spells_cost_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    cost_reduction::more_if_an_opponent_targets_your::<2>(q, source, player, targets, is_a_merfolk)
}

/// "Abilities your opponents activate that target a Merfolk you control cost {2} more to activate." An ability of a player's own, no
/// permanent's, is one they activate too.
fn abilities_cost_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let (Costed::Ability(..) | Costed::PlayerAbility(..)) = costed else { return CostDelta::NONE };
    cost_reduction::more_if_an_opponent_targets_your::<2>(q, source, player, targets, is_a_merfolk)
}

pub static CARD: CardDef = CardDef { cost_changes: &[spells_cost_more, abilities_cost_more], ..oracle::KOPALA_WARDEN_OF_WAVES };
