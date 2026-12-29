use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Legendary creatures you control get +1/+0 and gain indestructible until end of turn." (CR 611.2c, 608.2h): the creatures
/// that are legendary and their controller's as the ability resolves, one set for both; Hajar was sacrificed to pay.
fn legends_get_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legends: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.supertypes.legendary
        })
        .collect();
    instruction(g, |g| {
        for &id in &legends {
            cantrip_mechanics::pump(g, item.object, id, 1, 0);
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        legends_get_and_gain,
        "Sacrifice Hajar: Legendary creatures you control get +1/+0 and gain indestructible until end of turn.",
    )],
    ..oracle::HAJAR_LOYAL_BODYGUARD
};
