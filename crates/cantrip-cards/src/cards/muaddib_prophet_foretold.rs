use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::LANDFALL, you_have_delirium};
use cantrip_oracle as oracle;

/// Any spell, whatever its type or cost: "play the top card" is lands (`LibraryTopLands`) and spells for their mana costs.
fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time" (CR 401.2), and, "Delirium — As long as there are four or more card
    // types among cards in your graveyard, you may play the top card of your library" (CR 305.1, 601.3): the land or spell, at
    // normal timing and normal costs.
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::While(you_have_delirium, &[PlayRule::LibraryTopLands, PlayRule::LibraryTopSpells(any_spell, None)]),
    ],
    abilities: &[
        // "Landfall — Whenever a land you control enters, you may mill a card." (CR 701.17, 603.3d).
        triggered(LANDFALL, effects::may_mill_a_card, "Landfall \u{2014} Whenever a land you control enters, you may mill a card."),
    ],
    ..oracle::MUADDIB_PROPHET_FORETOLD
};
