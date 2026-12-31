use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile all graveyards. Draw a card." (CR 406.2, 121.1, 608.2c): the graveyards as they are when it resolves, in one move,
/// then the draw, which happens even where there was no card to exile (the ruling).
fn exile_graveyards_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_all_graveyards(g);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_player_exiles_a_card_from_their_graveyard, "{T}: Target player exiles a card from their graveyard.")
            .targets(&[targets::PLAYER]),
        ability(cost("{1}").and(EXILE_THIS), exile_graveyards_and_draw, "{1}, Exile this artifact: Exile all graveyards. Draw a card."),
    ],
    ..oracle::RELIC_OF_PROGENITUS
};
