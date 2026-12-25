use cantrip_api::*;
use cantrip_mechanics::{effects, empower, targets};
use cantrip_oracle as oracle;

/// "Draw a card. Empower Jace 2." The card is drawn first, then empower Jace makes the token if there is none and puts
/// the counters on the Jace token chosen (Fatehold Charm's ruling: never a nontoken Jace).
fn draw_and_empower(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    empower::jace(g, item.controller, item.object, 2)
}

static MODAL: ModalDef = modes(&[
    mode(draw_and_empower, "Draw a card. Empower Jace 2."),
    mode(effects::return_first_target_spell_or_permanent_to_hand, "Return target spell or creature to its owner's hand.").targets(&[targets::SPELL_OR_CREATURE]),
    mode(effects::creatures_you_control_get::<1, 2>, "Creatures you control get +1/+2 until end of turn."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FATEHOLD_CHARM };

pub static EXTRA: &[&CardDef] = &[&empower::JACE];
