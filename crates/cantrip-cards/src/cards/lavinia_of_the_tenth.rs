use cantrip_api::*;
use cantrip_mechanics::{detain, protection, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Detain each nonland permanent your opponents control with mana value 4 or less" (CR 701.35a): those permanents as the
/// ability resolves, and none an opponent gains later (the ruling); a token's mana value is 0 unless it copies something with a
/// mana cost (CR 202.3).
fn detain_the_small(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| !g.chars(id).is(CardType::Land) && g.mana_value(id) <= 4)
        .collect();
    detain::detain(g, item, &permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Red as u8 }>("Protection from red")],
    abilities: &[triggered(
        THIS_ENTERS,
        detain_the_small,
        "When Lavinia enters, detain each nonland permanent your opponents control with mana value 4 or less.",
    )],
    ..oracle::LAVINIA_OF_THE_TENTH
};
