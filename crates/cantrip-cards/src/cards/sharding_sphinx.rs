use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("MakeThopter", "create a 1/1 blue Thopter artifact creature token with flying?", "Chosen as the ability resolves", "Create a Thopter", "Don't");

/// "you may create a 1/1 blue Thopter artifact creature token with flying" (CR 603.2, 111.4, 608.2d): the "may" is asked as each
/// trigger resolves, one trigger for each artifact creature you control and player it dealt combat damage to (the rulings).
fn may_make_a_thopter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, item.controller, &tokens::THOPTER_BLUE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::artifact_creature_you_control_deals_combat_damage_to_player),
        may_make_a_thopter,
        "Whenever an artifact creature you control deals combat damage to a player, you may create a 1/1 blue Thopter artifact creature token with flying.",
    )],
    ..oracle::SHARDING_SPHINX
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER_BLUE];
