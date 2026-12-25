use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return, history, tokens, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

/// "You gain 3 life. Exile this artifact, then return it to the battlefield under its owner's control" (CR 400.7): what returns is
/// a new object, for which no Bead has been chosen.
fn gain_life_then_exile_and_return_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 3)?;
    g.end_sentence();
    exile_and_return(g, &[item.object])
}

static BEADS: ModalDef = modes(&[
    mode(effects::draw_a_card, "AV Bead — Draw a card."),
    mode(tokens::create_two_soldiers, "Communication Bead — Create two 1/1 white Soldier creature tokens."),
    mode(
        gain_life_then_exile_and_return_this,
        "Prime Bead — You gain 3 life. Exile this artifact, then return it to the battlefield under its owner's control.",
    ),
])
.allowed(history::mode_not_chosen_before);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        YOUR_END_STEP,
        &BEADS,
        "At the beginning of your end step, choose one that hasn't been chosen — • AV Bead — Draw a card. • Communication Bead — Create two 1/1 white Soldier creature tokens. • Prime Bead — You gain 3 life. Exile this artifact, then return it to the battlefield under its owner's control.",
    )],
    ..oracle::KIMOYO_BEADS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
