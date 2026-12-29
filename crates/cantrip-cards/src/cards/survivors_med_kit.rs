use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player loses all rad counters. Sacrifice this artifact." (CR 122.1i, 701.21a): the sacrifice is part of the
/// effect, whether or not the player had any.
fn lose_all_rad_and_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let rad = g.state().player(player).rad();
    g.remove_player_counters(player, PlayerCounter::Rad, rad);
    g.end_sentence();
    effects::sacrifice_self(g, item)
}

/// "Choose one that hasn't been chosen" (CR 700.2): the modes this artifact has chosen before are read from the event
/// history (`history::mode_not_chosen_before`); with all chosen the ability cannot be activated.
static MODAL: ModalDef = modes(&[
    mode(effects::draw_a_card, "Stimpak \u{2014} Draw a card."),
    mode(tokens::create_a_food_token, "Fancy Lads Snack Cakes \u{2014} Create a Food token."),
    mode(lose_all_rad_and_sacrifice, "RadAway \u{2014} Target player loses all rad counters. Sacrifice this artifact.").targets(&[targets::PLAYER]),
])
.allowed(history::mode_not_chosen_before);

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(
        cost("{1}, {T}"),
        &MODAL,
        "{1}, {T}: Choose one that hasn't been chosen \u{2014} Stimpak \u{2014} Draw a card; Fancy Lads Snack Cakes \u{2014} Create a Food token; or RadAway \u{2014} Target player loses all rad counters. Sacrifice this artifact.",
    )],
    ..oracle::SURVIVORS_MED_KIT
};
