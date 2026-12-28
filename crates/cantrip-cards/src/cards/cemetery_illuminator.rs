use cantrip_api::*;
use cantrip_mechanics::{graveyards, history, triggers};
use cantrip_oracle as oracle;

/// "A spell that shares a card type with a card exiled with this creature" (CR 205.2a, 607.2a): the card on top of the library
/// shares some one card type with a card exiled with this creature, each read where it is.
fn shares_a_type_with_a_card_exiled_with_this(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    q.exiled_with(q.linked_to(asker)).into_iter().any(|exiled| CardType::ALL.into_iter().any(|t| q.chars(card).is(t) && q.chars(exiled).is(t)))
}

/// "Once each turn" (CR 601.3): this ability has made no cast this turn, asked of the history (`history::permission_used_this_turn`).
fn once_each_turn(q: &dyn Query, asker: &Asker) -> bool {
    !history::permission_used_this_turn(q, asker)
}

/// The rule "you may cast a spell from the top of your library" that shares a type with a card exiled with this creature.
static TOP_SHARING_A_TYPE: &[PlayRule] = &[PlayRule::LibraryTopSpells(shares_a_type_with_a_card_exiled_with_this, None)];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        graveyards::exile_a_card_from_a_graveyard_with_this,
        "Whenever this creature enters or attacks, exile a card from a graveyard.",
    )],
    // "You may look at the top card of your library any time", and "once each turn, you may cast a spell from the top of your
    // library if it shares a card type with a card exiled with this creature" (CR 401.5, 601.3).
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::While(once_each_turn, TOP_SHARING_A_TYPE)],
    ..oracle::CEMETERY_ILLUMINATOR
};
