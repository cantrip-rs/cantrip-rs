use cantrip_api::*;
use cantrip_mechanics::{effects, storm, triggers};
use cantrip_oracle as oracle;

/// "The next instant or sorcery spell you cast" (CR 611.2f, 601.2a).
fn instant_or_sorcery_spell(q: &dyn Query, _: &Asker, spell: ObjectId, _: PlayerId) -> bool {
    let chars = q.chars(spell);
    chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
}

const STORM: &str = "Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)";

/// Flying and vigilance are core keywords (CR 702.9, 702.20). Ceaseless Tempest is an ability word (CR 207.2c): the spell gains
/// storm (CR 702.40a), beside any storm it has of its own, which triggers separately (CR 702.40b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::deals_combat_damage_to_player),
        effects::your_spells_gain_this_turn,
        "Ceaseless Tempest \u{2014} Whenever Storm deals combat damage to a player, the next instant or sorcery spell you cast this turn has storm.",
    )],
    delayed: &[storm::trigger(STORM)],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next instant or sorcery spell you cast this turn has storm.",
        gain: SpellGain { gains: instant_or_sorcery_spell, ability: 0 },
        next: true,
    }],
    ..oracle::STORM_FORCE_OF_NATURE
};
