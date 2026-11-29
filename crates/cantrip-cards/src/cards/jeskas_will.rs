use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, library, targets};
use cantrip_oracle as oracle;

/// "If you control a commander as you cast this spell" (CR 903.3d, 601.2b, 700.2a): a permanent on the battlefield that is a
/// commander, under the caster's control - whoever owns it. A commander in the command zone is not controlled, and a copy
/// of one is no commander (CR 707.2); `permanents_of` is the battlefield alone. Read once, as the modes are chosen.
fn controls_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander)
}

/// "Add {R} for each card in target opponent's hand." (CR 106.4, 608.2b, 608.2h): the cards in that opponent's hand
/// counted as the mode resolves, into the caster's pool; nothing if the opponent is no longer a legal target.
fn add_r_for_each_card_in_opponents_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let cards = cards_in_hand(g, opponent) as u32;
    g.add_mana(item.controller, Mana::R, cards);
    Ok(())
}

/// "Exile the top three cards of your library. You may play them this turn." (CR 406, 305.1, 514.2): see
/// `library::exile_top_play_this_turn`.
fn exile_top_three_play_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_this_turn(g, item.controller, 3);
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 601.2b, 700.2): one
/// mode, or either or both while the condition holds as the modes are chosen. Both run in printed order (CR 608.2c), so
/// the mana is in the pool when the cards are exiled.
static MODAL: ModalDef = modes(&[
    mode(add_r_for_each_card_in_opponents_hand, "Add {R} for each card in target opponent's hand.").targets(&[targets::OPPONENT]),
    mode(exile_top_three_play_this_turn, "Exile the top three cards of your library. You may play them this turn."),
])
.up_to_if(controls_a_commander, 2);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::JESKAS_WILL
};
