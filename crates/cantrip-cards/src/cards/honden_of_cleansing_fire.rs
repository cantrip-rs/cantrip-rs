use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "You gain 2 life for each Shrine you control" (CR 119.3, 608.2h): counted as the ability resolves, so none if the last has
/// left, this one included; Shrine is a word of the text (CR 612).
fn gain_2_life_for_each_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let shrines = permanents_with_subtype_you_control(g, item.controller, shrine) as i32;
    effects::gain_life(g, item, 2 * shrines)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        gain_2_life_for_each_shrine,
        "At the beginning of your upkeep, you gain 2 life for each Shrine you control.",
    )],
    ..oracle::HONDEN_OF_CLEANSING_FIRE
};
