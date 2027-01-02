use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 1 damage to each creature with flying your opponents control. Tap those creatures."
/// (CR 120.3, 701.26a): the damage is one event; "those creatures" are the ones it was dealt to as the damage was dealt, tapped
/// or not before, whatever became of the damage (a prevented or redirected one still taps the creature: the rulings).
fn damage_flyers_and_tap_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let flyers: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.keywords.has(Keyword::Flying) && opponents.contains(&g.controller(id))
        })
        .collect();
    let hits: Vec<(ObjectId, Target, u32)> = flyers.iter().map(|&id| (item.object, Target::Object(id), 1)).collect();
    g.damage_together(&hits);
    g.end_sentence();
    g.tap_together(&flyers);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_flyers_and_tap_them,
        "When this creature enters, it deals 1 damage to each creature with flying your opponents control. Tap those creatures.",
    )],
    ..oracle::THUNDERMAW_HELLKITE
};
