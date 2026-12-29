use cantrip_api::*;
use cantrip_mechanics::{hand, lands, select, targets, tokens, top_of_library};
use cantrip_oracle as oracle;

const TREEFOLK_TEXT: &str = "Reach\nThis token's power and toughness are each equal to the number of lands you control.";

/// The green Treefolk creature token with reach and "This token's power and toughness are each equal to the number of lands you
/// control." (CR 111.3, 604.3, 613.4a): its own ability, so a copy has it, and it counts its controller's lands.
pub static TREEFOLK: CardDef = CardDef {
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(Layer::PtDefine, lands::power_and_toughness_are_lands_you_control, "This token's power and toughness are each equal to the number of lands you control.").lost_pt(0, 0)],
    text: TREEFOLK_TEXT,
    ..tokens::TREEFOLK
};

pub static EMBLEM: CardDef = CardDef {
    name: "Wrenn and Seven emblem",
    has_cost: false,
    play_rules: &[PlayRule::MaximumHandSize(None)],
    text: "You have no maximum hand size.",
    ..CardDef::BLANK
};

/// +1: "Reveal the top four cards of your library. Put all land cards revealed this way into your hand and the rest into your
/// graveyard." (CR 701.20a, 404.3)
fn reveal_four_for_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 4);
    g.reveal(you, &revealed);
    let (lands, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.iter().partition(|&&card| g.chars(card).is(CardType::Land));
    g.return_to_hand_revealed(&lands);
    g.put_into_graveyard(&rest);
    Ok(())
}

/// 0: "Put any number of land cards from your hand onto the battlefield tapped." (CR 608.2d, 101.4): all at once, none a land play.
fn put_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_up_to_onto_battlefield_tapped(g, item.controller, item.object, select::land_cards(select::ANY_NUMBER))?;
    Ok(())
}

/// −3: "Create a green Treefolk creature token ..." (CR 701.7)
fn create_treefolk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &TREEFOLK, 1)?;
    Ok(())
}

/// −8: "Return all permanent cards from your graveyard to your hand. You get an emblem with "You have no maximum hand size.""
/// (CR 110.4a, 114.1, 402.2)
fn return_all_and_get_the_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let permanents: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| targets::is_permanent_card(&g.chars(card))).collect();
    g.return_to_hand(&permanents);
    g.end_sentence();
    tokens::create_emblem(g, you, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), reveal_four_for_lands, "+1: Reveal the top four cards of your library. Put all land cards revealed this way into your hand and the rest into your graveyard."),
        ability(loyalty(0), put_lands, "0: Put any number of land cards from your hand onto the battlefield tapped."),
        ability(loyalty(-3), create_treefolk, "\u{2212}3: Create a green Treefolk creature token with reach and \"This token's power and toughness are each equal to the number of lands you control.\""),
        ability(loyalty(-8), return_all_and_get_the_emblem, "\u{2212}8: Return all permanent cards from your graveyard to your hand. You get an emblem with \"You have no maximum hand size.\""),
    ],
    ..oracle::WRENN_AND_SEVEN
};
pub static EXTRA: &[&CardDef] = &[&TREEFOLK, &EMBLEM];
