use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, combat, encore, triggers};
use cantrip_oracle as oracle;

/// "It deals damage to the player or planeswalker it's attacking equal to the number of artifacts you control" (CR 120.3, 608.2h): the
/// artifacts counted, and what it is attacking read, as the ability resolves. One that has left the battlefield deals it to what
/// it was attacking then; one that stayed but left combat deals none (the ruling).
fn damage_what_it_attacks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(attacked) = combat::player_or_planeswalker_attacked(g, item.object) {
        let artifacts = artifacts_you_control(g, item.controller) as u32;
        g.damage(item.object, attacked, artifacts);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            damage_what_it_attacks,
            "Whenever this creature attacks, it deals damage to the player or planeswalker it's attacking equal to the number of artifacts you control.",
        ),
        encore::ability(
            mana("{5}{R}"),
            "Encore {5}{R} ({5}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::FATHOM_FLEET_SWORDJACK
};
