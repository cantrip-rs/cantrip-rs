use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library};
use cantrip_oracle as oracle;

/// "−4: Reveal the top two cards of your library. Put all land cards from among them onto the battlefield and the rest into your
/// hand." (CR 701.20a, 110.2a): the lands enter together, untapped; it is no land play and no draw.
fn minus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let shown = top_of_library(g, you, 2);
    g.reveal(you, &shown);
    g.end_sentence();
    let (lands, rest): (Vec<ObjectId>, Vec<ObjectId>) = shown.into_iter().partition(|&card| g.chars(card).is(CardType::Land));
    let lands: Vec<(ObjectId, PlayerId)> = lands.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&lands)?;
    g.return_to_hand_revealed(&rest);
    Ok(())
}

const TRAMPLE: u128 = Keywords::of(&[Keyword::Trample]).0;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(3), effects::gain_life_amount::<3>, "+3: You gain 3 life."),
        ability(loyalty(-4), minus_four, "\u{2212}4: Reveal the top two cards of your library. Put all land cards from among them onto the battlefield and the rest into your hand."),
        ability(loyalty(-12), effects::creatures_you_control_get_and_gain::<5, 5, TRAMPLE>, "\u{2212}12: Creatures you control get +5/+5 and gain trample until end of turn."),
    ],
    ..oracle::NISSA_NATURES_ARTISAN
};
