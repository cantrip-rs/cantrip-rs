use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, prevention, targets};
use cantrip_oracle as oracle;

/// "Activate only if you have more cards in hand than each opponent" (CR 602.5b): asked as the ability is activated. Joined
/// Researchers checks the same comparison the other way round.
fn you_have_more_cards_in_hand_than_each_opponent(q: &dyn Query, me: &Asker) -> bool {
    let mine = cards_in_hand(q, me.controller);
    q.state().opponents(me.controller).all(|opponent| mine > cards_in_hand(q, opponent))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        prevention::prevent_the_next_damage_to_first_target::<3>,
        "{T}: Prevent the next 3 damage that would be dealt to target creature this turn. Activate only if you have more cards in hand than each opponent.",
    )
    .targets(&[targets::CREATURE])
    .condition(you_have_more_cards_in_hand_than_each_opponent)],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt to target creature this turn.")],
    ..oracle::KITSUNE_BONESETTER
};
