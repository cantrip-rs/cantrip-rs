use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Scry 5, then reveal the top card of your library. If it's a creature card, you draw cards equal to its power and you gain life
/// equal to its toughness." The scry comes first and the revealed card's characteristics are read after it (CR 608.2c).
fn scry_five_then_draw_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(top) = effects::scry_then_reveal_top::<5>(g, item)? {
        if g.chars(top).is(CardType::Creature) {
            let power = g.chars(top).power.unwrap_or(0).max(0) as u32;
            let toughness = g.chars(top).toughness.unwrap_or(0).max(0);
            effects::draw(g, item, power)?;
            g.gain_life(item.controller, toughness);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], scry_five_then_draw_and_gain), ..oracle::NISSAS_REVELATION };
