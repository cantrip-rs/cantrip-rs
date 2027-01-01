use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast a noncreature or Robot spell from your hand without paying its mana cost": an
/// alternative cost this creature gives (CR 118.9, 601.2b), for no mana (X is 0, CR 107.3b; additional costs are still paid,
/// CR 118.9d), judged on the face being cast, Robot read through the words of this creature's text (CR 612.2).
fn once_each_of_your_turns(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    let c = q.chars(spell);
    player == asker.controller
        && q.state().turn.active == player
        && q.obj(spell).zone == Zone::hand(player)
        && (!c.is(CardType::Creature) || c.has_subtype(q.words(asker.source).subtype(Subtype::Robot)))
}

pub static CARD: CardDef = CardDef {
    spell_alternatives: &[SpellAlternative {
        text: "Once during each of your turns, you may cast a noncreature or Robot spell from your hand without paying its mana cost.",
        applies: once_each_of_your_turns,
        once_each_turn: true,
        cost: InsteadOfManaCost::WithoutPaying,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::VISION_SPECTRAL_SYNTHEZOID
};
