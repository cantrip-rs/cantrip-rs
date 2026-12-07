use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Tokens you control" (CR 111.1, 613.1f, layer 6) as `StaticDef::affects`: every token on the battlefield under the source's
/// controller's control, of any card type (Food, Treasure and creature tokens alike), by control and not ownership (CR 613.1b).
fn your_tokens(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _so_far: &Chars) -> bool {
    q.state().obj(affected).token && q.controller(affected) == q.controller(source)
}

// "Choose a Background" (CR 702.124k) is a partner variant: it modifies the rules for deck construction in the Commander variant
// and functions before the game begins (CR 702.124a), and does nothing in play. Which two cards may be a deck's commanders together
// is the deck rules' (`Cantrip.Decks.DeckRules`, which reads the Oracle text), as for Ganax, Astral Hunter.
pub static CARD: CardDef = CardDef {
    // "{T}: Add {G}.", the mana ability the tokens are given: Jaheira is the ability's origin, the token its source (CR 113.7).
    delayed: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    statics: &[static_ability(Layer::Ability, your_tokens, statics::grant_delayed_ability, "Tokens you control have \"{T}: Add {G}.\"")],
    ..oracle::JAHEIRA_FRIEND_OF_THE_FOREST
};
