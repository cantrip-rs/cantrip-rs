use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "As this creature enters, choose a player" (CR 614.12a): its controller chooses, among every player, before anyone
/// receives priority.
fn choose_a_player(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::a_player_as_enters(g, entering, "Protection")
}

fn protection_from_the_chosen_player(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(player) = q.state().chosen_player(q.linked_to(source)) {
        chars.protection_players |= 1 << player.0;
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_player),
    // "This creature has protection from the chosen player."
    statics: &[characteristic_defining(Layer::Ability, protection_from_the_chosen_player, "This creature has protection from the chosen player.")],
    ..oracle::TRUE_NAME_NEMESIS
};
