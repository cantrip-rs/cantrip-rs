use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creature spells you control": a creature spell on the stack controlled by the player who controls this permanent.
const CREATURE: u16 = TypeSet::of(&[CardType::Creature]).0;

/// "This spell can't be countered" and flash are the content JSON's keywords.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_spells_of_types::<CREATURE>, statics::cant_be_countered, "Creature spells you control can't be countered.").everywhere(),
        static_ability(Layer::Ability, statics::other_creatures_you_control, statics::have_trample, "Other creatures you control have trample."),
    ],
    ..oracle::SURRAK_DRAGONCLAW
};
