use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 black Rat creature token" (CR 111.1).
fn rat_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RAT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_nontoken_creature_you_control_leaves),
            rat_token,
            "Whenever Rat King or another nontoken creature you control leaves the battlefield, create a 1/1 black Rat creature token.",
        ),
        ability(
            cost("{2}").and(sacrifice(1, targets::token_you_control)),
            |g, item| effects::draw(g, item, 1),
            "{2}, Sacrifice a token: Draw a card.",
        ),
    ],
    ..oracle::RAT_KING_PALE_PIPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::RAT];
