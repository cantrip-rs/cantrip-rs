use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// The prevention, then the card (CR 608.2c), both as Restrain resolves.
fn restrain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::all_combat_damage_dealt_by_target_this_turn(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], restrain),
    granted_preventions: &[
        GrantedPreventionDef {
        text: "Prevent all combat damage that would be dealt by target attacking creature this turn.",
        ..prevention::COMBAT_DAMAGE_DEALT_BY
    },
    ],
    ..oracle::RESTRAIN
};
