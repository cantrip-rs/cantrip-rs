use cantrip_api::*;
use cantrip_mechanics::{greatest_power, lands_you_control, tokens};
use cantrip_oracle as oracle;

/// "−3: Draw cards equal to the greatest power among creatures you control." (CR 608.2h, 107.1b): read once as the ability
/// resolves; with no creature, or none of positive power, no card is drawn.
fn draw_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = u32::try_from(greatest_power::among_creatures_you_control(g, item.controller)).unwrap_or(0);
    g.draw(item.controller, count);
    Ok(())
}

/// The 6/6 green Wurm creature token (CR 111.4).
pub static WURM: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(6),
    ..token!(Wurm)
};

/// "−6: Create a 6/6 green Wurm creature token for each land you control." The lands are counted once (CR 608.2h) and the Wurms
/// are created together (CR 101.4).
fn wurm_for_each_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as u32;
    tokens::create(g, item.controller, &WURM, lands)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), tokens::create_a_3_3_beast, "+1: Create a 3/3 green Beast creature token."),
        ability(loyalty(-3), draw_greatest_power, "\u{2212}3: Draw cards equal to the greatest power among creatures you control."),
        ability(loyalty(-6), wurm_for_each_land, "\u{2212}6: Create a 6/6 green Wurm creature token for each land you control."),
    ],
    ..oracle::GARRUK_PRIMAL_HUNTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3, &WURM];
