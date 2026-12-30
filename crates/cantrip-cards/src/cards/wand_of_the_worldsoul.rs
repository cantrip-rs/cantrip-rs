use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "The next spell you cast this turn has convoke" (CR 611.2a, 702.51a): whatever spell it is.
fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId, _: PlayerId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(TAP, effects::your_spells_gain_this_turn, "{T}: The next spell you cast this turn has convoke."),
    ],
    delayed: &[given_pay_with(PayWith { convoke: true, ..PayWith::NONE }, "Convoke")],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next spell you cast this turn has convoke.",
        gain: SpellGain { gains: any_spell, ability: 0 },
        next: true,
    }],
    ..oracle::WAND_OF_THE_WORLDSOUL
};
