use cantrip_api::*;
use cantrip_mechanics::{effects, mana::your_unspent_mana_of, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Discard a card, then draw a card. If this is the second time this ability has resolved this turn, Ashling deals 2 damage
/// to each opponent and each creature they control. If it's the third time, add {R}{R}{R}{R}." (CR 608.2c, 608.2m): the history
/// counts the earlier resolutions of this ability of this Ashling this turn. A fourth and later one only discards and draws.
fn dance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let earlier = g.history().resolutions(item);
    effects::discard_then_draw(g, item, 1)?;
    match earlier {
        1 => effects::damage_each_opponent_and_each_creature_they_control(g, item, 2),
        2 => g.add_mana(item.controller, Mana::R, 4),
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "You don't lose unspent red mana as steps and phases end."
    mana_kept: &[your_unspent_mana_of::<{ Color::Red as usize }>],
    abilities: &[triggered(
        MAGECRAFT,
        dance,
        "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, discard a card, then draw a card. If this is the second time this ability has resolved this turn, Ashling deals 2 damage to each opponent and each creature they control. If it's the third time, add {R}{R}{R}{R}.",
    )
    .produces_mana()],
    ..oracle::ASHLING_FLAME_DANCER
};
