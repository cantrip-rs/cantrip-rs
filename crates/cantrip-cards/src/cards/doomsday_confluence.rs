use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Each player sacrifices a nonartifact creature of their choice" (CR 701.21a, 101.4): in turn order from the active player, each
/// knowing the choices before theirs, then all at once.
fn each_player_sacrifices_a_nonartifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::each_player_sacrifices(g, item.object, 1, |q, id| q.chars(id).is(CardType::Creature) && !q.chars(id).is(CardType::Artifact))?;
    Ok(())
}

/// "Create a 3/3 black Dalek artifact creature token with menace" (CR 111.4).
fn create_a_dalek(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DALEK, 1)?;
    Ok(())
}

/// "Choose X. You may choose the same mode more than once." (CR 601.2b, 700.2d): the modes are chosen as the spell is cast, once X is
/// announced, and are carried out in the order printed, one chosen more than once that many times in a row (CR 608.2c).
static MODES: ModalDef = modes(&[
    mode(each_player_sacrifices_a_nonartifact_creature, "Each player sacrifices a nonartifact creature of their choice."),
    mode(create_a_dalek, "Create a 3/3 black Dalek artifact creature token with menace."),
    mode(effects::each_opponent_discards_a_card, "Each opponent discards a card."),
])
.choose_x();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODES), ..oracle::DOOMSDAY_CONFLUENCE };

pub static EXTRA: &[&CardDef] = &[&tokens::DALEK];
