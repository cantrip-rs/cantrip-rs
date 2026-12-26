use cantrip_api::*;
use cantrip_mechanics::attach;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}").and(TAP), attach::attach_target_aura_to_another_creature,
        "{4}, {T}: Attach target Aura attached to a creature to another creature.")
        .targets(&[attach::AURA_ATTACHED_TO_A_CREATURE])],
    ..oracle::CROWN_OF_THE_AGES
};
