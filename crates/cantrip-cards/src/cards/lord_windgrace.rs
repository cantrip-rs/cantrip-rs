use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, effects, hand, targets, tokens};
use cantrip_oracle as oracle;

/// +2: "Discard a card, then draw a card. If a land card is discarded this way, draw an additional card." (CR 701.9, 608.2c.) With
/// an empty hand the draw still happens. The card discarded is judged where the discard put it, and one whose characteristics
/// are undefined there is no land card (CR 701.9c).
fn discard_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = choose_from_hand(g, you, item.object, 1)?;
    let discarded = g.discard_together(&chosen);
    g.draw(you, 1);
    let land = discarded.iter().any(|&card| hand::discarded_chars(g, card).is_some_and(|c| c.is(CardType::Land)));
    if land {
        g.end_sentence();
        g.draw(you, 1);
    }
    Ok(())
}

/// −11: "Destroy up to six target nonland permanents, then create six 2/2 green Cat Warrior creature tokens with forestwalk."
/// (CR 701.8, 111.1): all destroyed at once, and six tokens however many targets there are or are left.
fn destroy_up_to_six_then_six_cats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_each_target(g, item)?;
    tokens::create(g, item.controller, &tokens::CAT_WARRIOR_FORESTWALK, 6)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            discard_then_draw,
            "+2: Discard a card, then draw a card. If a land card is discarded this way, draw an additional card.",
        ),
        ability(
            loyalty(-3),
            effects::return_targets_to_battlefield,
            "\u{2212}3: Return up to two target land cards from your graveyard to the battlefield.",
        )
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.between(0, 2)]),
        ability(
            loyalty(-11),
            destroy_up_to_six_then_six_cats,
            "\u{2212}11: Destroy up to six target nonland permanents, then create six 2/2 green Cat Warrior creature tokens with forestwalk.",
        )
        .targets(&[targets::NONLAND_PERMANENT.between(0, 6)]),
    ],
    ..oracle::LORD_WINDGRACE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_WARRIOR_FORESTWALK];
