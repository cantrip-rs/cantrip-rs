use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "The next spell you cast this turn has convoke" (CR 611.2f, 702.51a): whatever spell it is.
fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId, _: PlayerId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::your_spells_gain_this_turn,
        "Whenever this creature attacks, the next spell you cast this turn has convoke.",
    )],
    delayed: &[given_pay_with(PayWith { convoke: true, ..PayWith::NONE }, "Convoke")],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next spell you cast this turn has convoke.",
        gain: SpellGain { gains: any_spell, ability: 0 },
        next: true,
    }],
    ..oracle::FLOCKCHASER_PHANTOM
};
