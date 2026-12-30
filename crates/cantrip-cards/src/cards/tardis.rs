use cantrip_api::*;
use cantrip_mechanics::{crew::crew, effects, lands, statics, triggers};
use cantrip_oracle as oracle;

fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId, _: PlayerId) -> bool {
    true
}

/// "You may planeswalk" is no question here: a player may planeswalk only during a Planechase game (CR 701.31a), which Cantrip doesn't
/// play, and in any other game nothing happens.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::your_spells_gain_this_turn,
            "Whenever this Vehicle attacks, if you control a Time Lord, the next spell you cast this turn has cascade and you may planeswalk.",
        )
        .condition(statics::you_control_a::<{ lands::sub(Subtype::TimeLord) }>),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    delayed: &[triggers::CASCADE],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next spell you cast this turn has cascade.",
        gain: SpellGain { gains: any_spell, ability: 0 },
        next: true,
    }],
    ..oracle::TARDIS
};
