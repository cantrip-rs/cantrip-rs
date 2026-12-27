use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may choose not to untap this artifact during your untap step." (CR 502.3)
    may_not_untap: true,
    abilities: &[ability(
        cost("{2}, {T}").and(sacrifice(1, targets::filters::creature)),
        effects::gain_control_of_target_while_you_control_source_and_it_is_tapped,
        "{2}, {T}, Sacrifice a creature: Gain control of target creature for as long as you control this artifact and this artifact remains tapped.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::HELM_OF_POSSESSION
};
