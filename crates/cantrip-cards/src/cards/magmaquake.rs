use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Magmaquake deals X damage to each creature without flying and each planeswalker." (CR 120.3, 608.2c): one event dealt to every
/// creature without flying and every planeswalker on the battlefield as it resolves; a creature with flying is not dealt damage.
fn magmaquake_deals_x_to_each_creature_without_flying_and_each_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_planeswalker_where(g, item, item.x, |g: &dyn Game, id| {
        g.chars(id).is(CardType::Planeswalker) || !g.chars(id).keywords.has(Keyword::Flying)
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], magmaquake_deals_x_to_each_creature_without_flying_and_each_planeswalker),
    ..oracle::MAGMAQUAKE
};
