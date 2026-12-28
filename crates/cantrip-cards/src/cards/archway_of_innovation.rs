use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::lands::{enters_tapped_unless_you_control, sub};
use cantrip_oracle as oracle;

/// "The next spell you cast this turn has improvise" (CR 611.2a, 702.126a): whatever spell it is.
fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId, _: PlayerId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control::<{ sub(Subtype::Island) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(
            cost("{U}, {T}"),
            effects::your_spells_gain_this_turn,
            "{U}, {T}: The next spell you cast this turn has improvise. (Your artifacts can help cast that spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)",
        ),
    ],
    delayed: &[given_pay_with(PayWith { improvise: true, ..PayWith::NONE }, "Improvise")],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next spell you cast this turn has improvise.",
        gain: SpellGain { gains: any_spell, ability: 0 },
        next: true,
    }],
    ..oracle::ARCHWAY_OF_INNOVATION
};
