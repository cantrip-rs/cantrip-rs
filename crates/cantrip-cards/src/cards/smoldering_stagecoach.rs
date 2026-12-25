use cantrip_api::*;
use cantrip_mechanics::{crew, statics, triggers};
use cantrip_oracle as oracle;

fn instant_spell(q: &dyn Query, _: &Asker, spell: ObjectId, _: PlayerId) -> bool {
    q.chars(spell).is(CardType::Instant)
}

fn sorcery_spell(q: &dyn Query, _: &Asker, spell: ObjectId, _: PlayerId) -> bool {
    q.chars(spell).is(CardType::Sorcery)
}

/// "The next instant spell and the next sorcery spell you cast this turn each have cascade" (CR 611.2f): two effects, each used
/// up by a spell of its own type.
fn next_instant_and_next_sorcery_have_cascade(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.spells_gain_this_turn(item, 0);
        g.spells_gain_this_turn(item, 1);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            next_instant_and_next_sorcery_have_cascade,
            "Whenever this Vehicle attacks, the next instant spell and the next sorcery spell you cast this turn each have cascade.",
        ),
        crew::crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_is_instant_and_sorcery_cards_in_your_graveyard,
        "Smoldering Stagecoach's power is equal to the number of instant and sorcery cards in your graveyard.",
    )
    .lost_pt(0, 5)],
    delayed: &[triggers::CASCADE],
    lasting_spell_gains: &[
        LastingSpellGain {
            text: "The next instant spell you cast this turn has cascade.",
            gain: SpellGain { gains: instant_spell, ability: 0 },
            next: true,
        },
        LastingSpellGain {
            text: "The next sorcery spell you cast this turn has cascade.",
            gain: SpellGain { gains: sorcery_spell, ability: 0 },
            next: true,
        },
    ],
    ..oracle::SMOLDERING_STAGECOACH
};
