use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain 5 life. Shuffle this artifact and your graveyard into their owner's library." (CR 119.3, 701.24c-d): the life
/// first; then the artifact, if it is still on the battlefield (the ruling: one that has gone anywhere else is left where it
/// is, though in your own graveyard it goes with it), and your graveyard move at once. Your library is shuffled, and the
/// artifact's owner's too when that is another player, whether or not the artifact is still there (CR 701.24c-d).
fn gain_life_then_shuffle_this_and_your_graveyard_in(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.gain_life(you, 5);
    g.end_sentence();
    let owner = g.obj(item.object).owner;
    let mut cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    if g.is_on_battlefield(item.object) {
        cards.push(item.object);
    }
    g.put_into_library(&cards, LibraryPlace::Top);
    g.shuffle(you);
    if owner != you {
        g.shuffle(owner);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}"),
        gain_life_then_shuffle_this_and_your_graveyard_in,
        "{2}, {T}: You gain 5 life. Shuffle this artifact and your graveyard into their owner's library.",
    )],
    ..oracle::ELIXIR_OF_IMMORTALITY
};
