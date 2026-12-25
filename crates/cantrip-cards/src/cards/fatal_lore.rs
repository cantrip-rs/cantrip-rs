use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to two target creatures that player controls" (CR 115.1a, 115.6, 700.2e): "that player" is the opponent who chose the mode; you
/// choose the creatures (the ruling).
const CREATURES_THAT_PLAYER_CONTROLS: TargetSpec =
    targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.between(0, 2).labelled("Creatures to destroy");

/// "You destroy up to two target creatures that player controls. They can't be regenerated. That player draws up to three
/// cards." (CR 608.2c-d, 701.19c): they draw with no creature chosen or destroyed too.
fn destroy_and_that_player_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.destroy_all_no_regen(&creatures);
    let Some(opponent) = item.opponent_choosing else { return Ok(()) };
    let drawn = effects::how_many_to_draw_up_to(g, opponent, item.object, 3)?;
    g.draw(opponent, drawn);
    Ok(())
}

/// "An opponent chooses one -" (CR 700.2e): as the spell is cast, the opponent being one of your choice.
static MODAL: ModalDef = modes(&[
    mode(|g, item| effects::draw(g, item, 3), "You draw three cards."),
    mode(
        destroy_and_that_player_draws,
        "You destroy up to two target creatures that player controls. They can't be regenerated. That player draws up to three cards.",
    )
    .targets(&[CREATURES_THAT_PLAYER_CONTROLS]),
])
.an_opponent_chooses();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FATAL_LORE };
