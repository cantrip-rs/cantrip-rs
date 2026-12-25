use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, library, prevention};
use cantrip_oracle as oracle;

/// "That player exiles all cards from their library" (CR 406.2).
fn that_player_exiles_their_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let library: Vec<ObjectId> = g.state().library_cards(player).collect();
    g.exile_all(&library);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::ExileTheTopCardOfYourLibrary,
            "Cumulative upkeep—Exile the top card of your library. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(cumulative_upkeep::A_PLAYER_DOESNT_PAY_THIS, that_player_exiles_their_library, "When a player doesn't pay this enchantment's cumulative upkeep, that player exiles all cards from their library."),
        ability(library::exile_top_cost(1), prevention::next_damage_to_you_this_turn::<1>, "Exile the top card of your library: Prevent the next 1 damage that would be dealt to you this turn."),
    ],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents up to 1 damage",
        ..prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to you this turn.")
    }],
    ..oracle::THOUGHT_LASH
};
