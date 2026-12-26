use cantrip_api::*;
use cantrip_mechanics::{effects, hand, lands_you_control, tokens};
use cantrip_oracle as oracle;

/// "You may put a land card from your hand onto the battlefield. If you control ten or more lands, flip this creature." (CR 608.2d,
/// 710.4): the put is optional, and the lands are counted after it, so the land put here can be the tenth.
fn put_a_land_from_hand_then_flip_at_ten_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_onto_battlefield(g, item.controller, item.object, |chars| chars.is(CardType::Land))?;
    if lands_you_control(g, item.controller) >= 10 {
        effects::flip_self(g, item)?;
    }
    Ok(())
}

/// "Create an X/X green Elemental creature token, where X is the number of lands you control" (CR 111.4, 107.3): X is counted as the
/// ability resolves, so the token is X/X as it is made.
fn create_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let size = lands_you_control(g, item.controller) as i32;
    tokens::create_sized(g, item.object, item.controller, &tokens::ELEMENTAL_X_X_GREEN, (size, size), 1)?;
    Ok(())
}

/// Dokai, Weaver of Life, the flipped half (CR 710.1b): an ability that makes an X/X Elemental for {4}{G}{G} and {T}.
pub static FLIPPED: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{G}{G}").and(TAP),
        create_an_elemental,
        "{4}{G}{G}, {T}: Create an X/X green Elemental creature token, where X is the number of lands you control.",
    )],
    ..oracle::DOKAI_WEAVER_OF_LIFE
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        put_a_land_from_hand_then_flip_at_ten_lands,
        "{T}: You may put a land card from your hand onto the battlefield. If you control ten or more lands, flip this creature.",
    )],
    flip: Some(&FLIPPED),
    ..oracle::BUDOKA_GARDENER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_X_X_GREEN];
