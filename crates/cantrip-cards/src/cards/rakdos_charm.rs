use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Each creature deals 1 damage to its controller." Every creature on the battlefield as the spell resolves is the source of
/// its own 1 damage (so its lifelink, infect and the like apply, CR 120.3, 702.15b), dealt to whoever controls it then - not
/// its owner (CR 110.2) - and all of it is one simultaneous damage event (CR 120.4, 603.2c).
fn each_creature_damages_its_controller(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .map(|creature| (creature, Target::Player(g.controller(creature)), 1))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

/// "Choose one —" as the spell is cast (CR 700.2a), the chosen mode's target chosen with it (CR 601.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::exile_first_target_players_graveyard, "Exile target player's graveyard.").targets(&[targets::PLAYER]),
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(each_creature_damages_its_controller, "Each creature deals 1 damage to its controller."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::RAKDOS_CHARM };
