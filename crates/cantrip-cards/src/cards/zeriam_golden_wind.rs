use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 white Griffin creature token with flying." (CR 111.1): one, under the controller of the ability.
fn create_a_griffin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GRIFFIN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // Once for each Griffin and each player it dealt combat damage to (CR 510.2, 603.2), Zeriam among them.
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Griffin) }>),
        create_a_griffin,
        "Whenever a Griffin you control deals combat damage to a player, create a 2/2 white Griffin creature token with flying.",
    )],
    ..oracle::ZERIAM_GOLDEN_WIND
};

pub static EXTRA: &[&CardDef] = &[&tokens::GRIFFIN];
