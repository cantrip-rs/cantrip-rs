use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target colorless nonland permanent" (CR 115.1, 105.2c): a permanent with no color that is not a land, a colorless
/// artifact or a face-down creature (CR 708.2a) among them.
fn colorless_nonland_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONLAND_PERMANENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_empty())
}

static TEXT: &str = "{1}, Sacrifice this creature: Choose one \u{2014} \u{2022} This creature deals 2 damage to target creature. \u{2022} Destroy target colorless nonland permanent.";

static MODES: ModalDef = modes(&[
    mode(effects::damage_first_target::<2>, "This creature deals 2 damage to target creature.").targets(&[targets::CREATURE]),
    mode(effects::destroy_first_target,"Destroy target colorless nonland permanent.").targets(&[target(colorless_nonland_permanent)]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(cost("{1}").and(SACRIFICE_THIS), &MODES, TEXT)],
    ..oracle::GOBLIN_CRATERMAKER
};
