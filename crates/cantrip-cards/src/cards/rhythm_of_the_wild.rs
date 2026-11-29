use cantrip_api::*;
use cantrip_mechanics::riot;
use cantrip_mechanics::statics::{cant_be_countered, your_creatures, your_spells_of_types};
use cantrip_oracle as oracle;

/// "Creature spells you control": a creature spell on the stack controlled by the player who controls this permanent.
const CREATURE: u16 = TypeSet::of(&[CardType::Creature]).0;

/// "Nontoken creatures you control" (CR 111.1, 613.1f): `your_creatures` that are not tokens, as the earlier layers made them.
/// Riot is judged on a permanent as it would exist on the battlefield (CR 614.12), so a card entering as a creature has it and
/// a creature card entering as a noncreature does not (the card's rulings).
fn nontoken_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    !q.state().obj(affected).token && your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            your_spells_of_types::<CREATURE>,
            cant_be_countered,
            "Creature spells you control can't be countered.",
        )
        .everywhere(),
        static_ability(Layer::Ability, nontoken_creatures_you_control, riot::have_riot, "Nontoken creatures you control have riot."),
    ],
    ..oracle::RHYTHM_OF_THE_WILD
};
