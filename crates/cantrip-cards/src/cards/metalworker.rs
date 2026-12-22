use cantrip_api::*;
use cantrip_mechanics::{mana, select};
use cantrip_oracle as oracle;

/// "Reveal any number of artifact cards in your hand. Add {C}{C} for each card revealed this way."
fn add_for_artifacts(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    mana::reveal_from_hand_and_add_for_each(g, asker, select::artifact_cards(select::ANY_NUMBER), Mana::C, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(add_for_artifacts), "{T}: Reveal any number of artifact cards in your hand. Add {C}{C} for each card revealed this way.")],
    ..oracle::METALWORKER
};
