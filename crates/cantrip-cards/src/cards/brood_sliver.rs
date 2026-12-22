use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CreateToken", "create a 1/1 colorless Sliver creature token?", "", "Create", "Don't");

/// "Its controller may create a 1/1 colorless Sliver creature token" (CR 111.2): the Sliver's controller as the ability
/// resolves, or as it last existed (CR 608.2h), is asked and gets the token; a player who has left the game is not (CR 800.4a).
fn its_controller_may_create_a_sliver(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(sliver) = item.subject.object() else { return Ok(()) };
    let player = g.controller(sliver);
    if g.state().in_game(player)
        && effects::ask_may(g, player, item.object, Purpose::Ask(&ASK))?
    {
        tokens::create(g, player, &tokens::SLIVER, 1)?;
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::SLIVER];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::a_subtype_deals_combat_damage_to_a_player::<{ lands::sub(Subtype::Sliver) }>),
        its_controller_may_create_a_sliver,
        "Whenever a Sliver deals combat damage to a player, its controller may create a 1/1 colorless Sliver creature token.",
    )],
    ..oracle::BROOD_SLIVER
};
