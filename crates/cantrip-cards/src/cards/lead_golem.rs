use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it doesn't untap during its controller's next untap step." (CR 502.3, 611.2a): the
/// creature itself, through the next untap step of whoever controls it then. Apes of Rath prints it too.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::this_doesnt_untap_during_its_controllers_next_untap_step,
        "Whenever this creature attacks, it doesn't untap during its controller's next untap step.",
    )],
    ..oracle::LEAD_GOLEM
};
