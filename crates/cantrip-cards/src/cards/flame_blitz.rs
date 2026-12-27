use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, this enchantment deals 5 damage to each planeswalker." (CR 513.1, 120.3): only planeswalkers
/// are dealt the damage, whoever controls them; creatures and players are not. Cycling is CR 702.29a.
fn five_damage_to_each_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_planeswalker_where(g, item, 5, |g: &dyn Game, id| g.chars(id).is(CardType::Planeswalker));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_END_STEP, five_damage_to_each_planeswalker, "At the beginning of your end step, this enchantment deals 5 damage to each planeswalker."),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::FLAME_BLITZ
};
