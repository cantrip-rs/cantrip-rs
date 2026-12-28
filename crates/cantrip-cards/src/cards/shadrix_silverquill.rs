use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

fn create_an_inkling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        tokens::create(g, player, &tokens::INKLING_2_1, 1)?;
    }
    Ok(())
}

/// "Target player puts a +1/+1 counter on each creature they control" (CR 122.1, 608.2): all at once, and that player puts them.
fn puts_counters_on_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let counters: Vec<(PlayerId, ObjectId, CounterKind, i32)> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).map(|id| (player, id, CounterKind::PlusOne, 1)).collect();
    g.add_counters_together_by(&counters);
    Ok(())
}

/// Two modes need two players to target (CR 700.2a): with fewer no two can be chosen, and the ability is removed (CR 603.3c).
fn a_mode_for_each_of_two_players(q: &dyn Query, asker: &Asker, _: u8) -> bool {
    targets::two_players_can_be_targeted(q, asker)
}

static CHOOSE_TWO: Question = Question::new(
    "ChooseModes",
    "choose two modes?",
    "Each mode must target a different player. If you choose none, the ability is removed from the stack.",
    "Choose two",
    "Choose none",
);

static MODAL: ModalDef = modes(&[
    mode(create_an_inkling, "Target player creates a 2/1 white and black Inkling creature token with flying.").targets(&[targets::PLAYER]),
    mode(effects::target_player_draws_and_loses_life::<1, 1>, "Target player draws a card and loses 1 life.")
        .targets(&[targets::PLAYER_OTHER_THAN_THOSE_CHOSEN]),
    mode(puts_counters_on_their_creatures, "Target player puts a +1/+1 counter on each creature they control.")
        .targets(&[targets::PLAYER_OTHER_THAN_THOSE_CHOSEN]),
])
.choose(2, 2)
.may(&CHOOSE_TWO)
.allowed(a_mode_for_each_of_two_players);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        BEGINNING_OF_YOUR_COMBAT,
        &MODAL,
        "At the beginning of combat on your turn, you may choose two. Each mode must target a different player.\n\u{2022} Target player creates a 2/1 white and black Inkling creature token with flying.\n\u{2022} Target player draws a card and loses 1 life.\n\u{2022} Target player puts a +1/+1 counter on each creature they control.",
    )],
    ..oracle::SHADRIX_SILVERQUILL
};

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];
