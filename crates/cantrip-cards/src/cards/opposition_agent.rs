use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Your opponents" and "an opponent" (CR 102.3), of the player searching their library: a player still in the game who is not you.
fn an_opponent(q: &dyn Query, asker: &Asker, searcher: PlayerId) -> bool {
    q.state().opponents(asker.controller).any(|opponent| opponent == searcher)
}

/// "While an opponent is searching their library, they exile each card they find. You may play those cards for as long as they remain
/// exiled, and you may spend mana as though it were mana of any color to cast them" (CR 614.1a, 601.3, 609.4b): the permission is
/// about the cards, so it outlasts this creature.
const THEY_EXILE_EACH_CARD_THEY_FIND: ExilesFound = ExilesFound {
    applies: an_opponent,
    grant: PlayGrant { lands: true, any_color: true, ..PlayGrant::CAST },
    hint: "it's exiled, and this creature's controller may play it",
};

pub static CARD: CardDef = CardDef {
    controls_searchers: &[an_opponent],
    exiles_found: &[THEY_EXILE_EACH_CARD_THEY_FIND],
    ..oracle::OPPOSITION_AGENT
};
