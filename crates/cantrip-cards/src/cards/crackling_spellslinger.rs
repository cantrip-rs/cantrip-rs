use cantrip_api::*;
use cantrip_mechanics::{effects, library, storm, triggers};
use cantrip_oracle as oracle;

fn instant_or_sorcery_spell(q: &dyn Query, _: &Asker, spell: ObjectId, _: PlayerId) -> bool {
    library::instant_or_sorcery_card(q, spell)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::your_spells_gain_this_turn,
        "When this creature enters, if you cast it, the next instant or sorcery spell you cast this turn has storm. (When you cast that spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)",
    )
    .condition(triggers::if_you_cast_it)],
    delayed: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)")],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next instant or sorcery spell you cast this turn has storm.",
        gain: SpellGain { gains: instant_or_sorcery_spell, ability: 0 },
        next: true,
    }],
    ..oracle::CRACKLING_SPELLSLINGER
};
