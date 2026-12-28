use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select};
use cantrip_oracle as oracle;

/// II and III: "Each player returns two land cards from their graveyard to the battlefield" (CR 101.4): in turn order each
/// player chooses two land cards in their own graveyard, untargeted; one with a single land card there returns that one (ruling
/// 2018-04-27), and one with none returns nothing. Then the chosen cards enter all at once, each under its owner's control.
fn each_player_returns_two_land_cards_to_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut entering = Vec::new();
    let order: Vec<PlayerId> = g.state().apnap().collect();
    players::each_in_turn(g, &order, |g, player| {
        let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
        let lands: Vec<ObjectId> = graveyard.iter().copied().filter(|&card| g.chars(card).is(CardType::Land)).collect();
        if !lands.is_empty() {
            let rule = Selection::listed(select::as_many_as_can(2), &graveyard, lands).called("land card");
            let chosen = choose::select(g, player, item.object, Purpose::PutOntoBattlefield, graveyard, rule)?;
            entering.extend(chosen.into_iter().map(|card| (card, player, false, player)));
        }
        Ok(())
    })?;
    g.put_all_onto_battlefield_by(&entering, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::destroy_all_of_type::<{ CardType::Land as u8 }>, "I \u{2014} Destroy all lands."),
        chapter(2, each_player_returns_two_land_cards_to_the_battlefield, "II, III \u{2014} Each player returns two land cards from their graveyard to the battlefield."),
        chapter(3, each_player_returns_two_land_cards_to_the_battlefield, "II, III \u{2014} Each player returns two land cards from their graveyard to the battlefield."),
    ],
    ..oracle::FALL_OF_THE_THRAN
};
