use cantrip_api::*;
use cantrip_mechanics::{hand, select};
use cantrip_oracle as oracle;

/// "Draw a card, then exile a card from your hand. If cards with five or more different mana values are exiled with Azor's
/// Gateway, you gain 5 life, untap Azor's Gateway, and transform it." (CR 608.2c, 607.2a, 202.3): the card is exiled face up
/// (the ruling), its mana value read in exile, where {X} is 0 and a split card has one combined value (CR 202.3e, 709.4b).
/// A Gateway that has left the battlefield keeps what it exiled, and is neither untapped nor transformed (CR 400.7).
fn draw_exile_then_maybe_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.end_sentence();
    hand::exile_from_your_hand_with(g, item, select::cards(select::as_many_as_can(1)))?;
    g.end_sentence();
    let mut values: Vec<u32> = g.exiled_with(g.linked(item)).into_iter().map(|card| g.mana_value(card)).collect();
    values.sort_unstable();
    values.dedup();
    if values.len() >= 5 {
        g.gain_life(item.controller, 5);
        g.untap(item.object);
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "Add X mana of any one color, where X is your life total" (CR 106.5, 605.1a): none at a life total of 0 or less.
fn add_life_total_mana_of_one_color(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let life = g.state().player(asker.controller).life;
    if let Some(color) = color
        && life > 0
    {
        g.add_mana(asker.controller, color.mana(), life as u32);
    }
    Ok(())
}

/// Sanctum of the Sun; "Transforms from Azor's Gateway" is reminder text.
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_life_total_mana_of_one_color).choose_color(),
        "{T}: Add X mana of any one color, where X is your life total.",
    )],
    ..oracle::SANCTUM_OF_THE_SUN
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        draw_exile_then_maybe_transform,
        "{1}, {T}: Draw a card, then exile a card from your hand. If cards with five or more different mana values are exiled with Azor's Gateway, you gain 5 life, untap Azor's Gateway, and transform it.",
    )],
    back: Some(&BACK),
    ..oracle::AZORS_GATEWAY
};
