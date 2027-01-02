use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Each creature spell you cast costs {1} less to cast if it has mutate." (CR 601.2f, 118.7a): the spell has the ability,
/// whatever it is cast for (the ruling), and a generic reduction takes only the generic part.
fn creature_spells_with_mutate_cost_1_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if has_way_of_its_own(q, spell, WayKind::Mutate) => {
            cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 1)
        }
        _ => CostDelta::NONE,
    }
}

/// "Whenever you cast a creature spell, if it has mutate" (CR 603.2, 603.4): whether a spell has mutate is what the spell is,
/// so there is nothing for the "if" to find changed as the ability resolves, and it resolves though the spell was countered
/// (the ruling).
fn you_cast_a_creature_spell_with_mutate(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if has_way_of_its_own(q, *spell, WayKind::Mutate) => triggers::creature_spell_you_cast(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[creature_spells_with_mutate_cost_1_less],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_mutate),
        effects::draw_then_discard::<1, 1>,
        "Whenever you cast a creature spell, if it has mutate, draw a card, then discard a card.",
    )],
    ..oracle::POLLYWOG_SYMBIOTE
};
