use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, triggers::EACH_PLAYERS_UPKEEP};
use cantrip_oracle as oracle;

/// "Prevent the next 1 damage that would be dealt by this artifact this turn." (CR 615.1, 615.7): a shield of 1 on the damage
/// this permanent would deal, to whomever; each activation makes its own shield.
fn prevent_next_1_damage_dealt_by_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::Next(1));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EACH_PLAYERS_UPKEEP,
            |g, item| effects::damage_that_player(g, item, 1),
            "At the beginning of each player's upkeep, this artifact deals 1 damage to that player.",
        ),
        ability(cost("{2}"), prevent_next_1_damage_dealt_by_this, "{2}: Prevent the next 1 damage that would be dealt by this artifact this turn."),
    ],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents 1 damage dealt by this artifact",
        ..prevention::DAMAGE_DEALT_BY.text("Prevent the next 1 damage that would be dealt by this artifact this turn.")
    }],
    ..oracle::BARBED_WIRE
};
