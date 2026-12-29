use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Discard a land card or Shrine card" (CR 701.9a, 701.9c).
fn land_or_shrine_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    let chars = q.chars(card);
    chars.is(CardType::Land) || chars.has_subtype(q.words(asker.source).subtype(Subtype::Shrine))
}

/// "This deals X damage to target creature or planeswalker, where X is the number of Shrines you control." (CR 608.2h):
/// counted as the ability resolves, this one among them if it is still there.
fn damage_for_each_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    g.damage(item.object, Target::Object(target), x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(discard(1, land_or_shrine_card)),
        damage_for_each_shrine,
        "{1}, Discard a land card or Shrine card: Sanctum of Shattered Heights deals X damage to target creature or planeswalker, where X is the number of Shrines you control.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::SANCTUM_OF_SHATTERED_HEIGHTS
};
