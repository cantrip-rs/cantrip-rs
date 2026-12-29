use cantrip_api::*;
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_an_opponent;
use cantrip_mechanics::{effects, history, lands, library, targets};
use cantrip_oracle as oracle;

/// "This creature deals 4 damage to each other opponent.": every opponent but the one the Dragons damaged.
fn four_to_each_other_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_other_opponent(g, item, item.object, 4)
}

/// "Choose one that hasn't been chosen this turn" (CR 700.2, 603.3c).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact that opponent controls.").targets(&[targets::ARTIFACT_THAT_PLAYER_CONTROLS]),
    mode(four_to_each_other_opponent, "This creature deals 4 damage to each other opponent."),
    mode(library::exile_top_card_play_this_turn, "Exile the top card of your library. You may play it this turn."),
])
.allowed(history::mode_not_chosen_this_turn);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_an_opponent::<{ lands::sub(Subtype::Dragon) }>),
        &MODAL,
        "Whenever one or more Dragons you control deal combat damage to an opponent, choose one that hasn't been chosen this turn \u{2014} \u{2022} Destroy target artifact that opponent controls. \u{2022} This creature deals 4 damage to each other opponent. \u{2022} Exile the top card of your library. You may play it this turn.",
    )
    .sums_per_subject()],
    ..oracle::PARAPET_THRASHER
};
