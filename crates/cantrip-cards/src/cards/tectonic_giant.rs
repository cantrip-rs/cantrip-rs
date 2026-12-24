use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks or becomes the target of a spell an opponent controls" (CR 508.1m, 115.1, 603.2): one ability
/// with two conditions.
fn attacks_or_targeted_by_an_opponents_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::this_attacks(q, source, event).or_else(|| triggers::this_targeted_by_an_opponents_spell(q, source, event))
}

static MODAL: ModalDef = modes(&[
    mode(effects::damage_each_opponent_n::<3>, "This creature deals 3 damage to each opponent."),
    mode(
        library::exile_top_two_choose_one_play_until_end_of_next_turn,
        "Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.",
    ),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when(EventMask(EventMask::ATTACKS.0 | EventMask::BECAME_TARGET.0), attacks_or_targeted_by_an_opponents_spell),
        &MODAL,
        "Whenever this creature attacks or becomes the target of a spell an opponent controls, choose one \u{2014} This creature deals 3 damage to each opponent.; or Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.",
    )],
    ..oracle::TECTONIC_GIANT
};
