use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 3/2 red and white Spirit creature token." (CR 111.1)
fn a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIRIT_3_2_RED_WHITE, 1)?;
    Ok(())
}

/// "+1: You may discard a card. If you do, draw two cards, then mill a card." (CR 608.2c, 701.17a)
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        g.end_sentence();
        g.draw(item.controller, 2);
        g.mill(item.controller, 1);
    }
    Ok(())
}

const DOUBLE_STRIKE_AND_VIGILANCE: u128 = Keywords::of(&[Keyword::DoubleStrike, Keyword::Vigilance]).0;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::CARDS_LEAVE_YOUR_GRAVEYARD, a_spirit, "Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature token.").once_per_batch(),
        ability(loyalty(1), plus_one, "+1: You may discard a card. If you do, draw two cards, then mill a card."),
        ability(
            loyalty(-4),
            effects::of_subtype_you_control_gain_until_end_of_turn::<{ lands::sub(Subtype::Spirit) }, DOUBLE_STRIKE_AND_VIGILANCE>,
            "\u{2212}4: Spirits you control gain double strike and vigilance until end of turn.",
        ),
    ],
    ..oracle::QUINTORIUS_HISTORY_CHASER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_3_2_RED_WHITE];
