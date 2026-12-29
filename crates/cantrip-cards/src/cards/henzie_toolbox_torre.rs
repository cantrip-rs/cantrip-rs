use cantrip_api::*;
use cantrip_mechanics::{blitz, commander};
use cantrip_oracle as oracle;

/// "Each creature spell you cast with mana value 4 or greater" (CR 202.3e: an {X} counts as announced).
fn your_big_creature_spells(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.chars(spell).is(CardType::Creature) && q.mana_value(spell) >= 4
}

/// "Blitz costs you pay cost {1} less for each time you've cast your commander from the command zone this game" (CR 118.7a,
/// 601.2f): any blitz ability's cost, its own or a given one, and no other part of the total, the commander tax least of all
/// (`CostDelta::less_of_keyword`: the owner's ruling, 2026-12-29).
fn blitz_costs_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if player == q.controller(source) && q.casting_for(spell, WayKind::Blitz) => {
            CostDelta::less_of_keyword(commander::times_cast_from_the_command_zone(q, player))
        }
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    spell_alternatives: &[blitz::granted(your_big_creature_spells, "Blitz\u{2014}its mana cost")],
    delayed: blitz::GIVEN,
    cost_changes: &[blitz_costs_less],
    ..oracle::HENZIE_TOOLBOX_TORRE
};
