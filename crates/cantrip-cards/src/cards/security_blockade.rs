use cantrip_api::*;
use cantrip_mechanics::{attach, prevention, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, create a 2/2 white Knight creature token with vigilance." (CR 111.1, 603.6a).
fn create_a_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KNIGHT, 1)?;
    Ok(())
}

/// "{T}: Prevent the next 1 damage that would be dealt to you this turn." (CR 615.7): you are the player the land's
/// controller answers to, so the shield goes on the ability's controller.
fn shield_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::Player(item.controller), 0, Shield::Next(1));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_a_knight,
        "When this Aura enters, create a 2/2 white Knight creature token with vigilance.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Prevent the next 1 damage that would be dealt to you this turn.\"",
    )],
    delayed: &[ability(TAP, shield_you, "{T}: Prevent the next 1 damage that would be dealt to you this turn.")],
    enchant: Some(targets::LAND),
    granted_preventions: &[GrantedPreventionDef { hint: "prevents up to 1 damage", ..prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to you this turn.") }],
    ..oracle::SECURITY_BLOCKADE
};
