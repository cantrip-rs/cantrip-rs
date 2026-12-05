use cantrip_api::*;
use cantrip_mechanics::{effects, power_up};
use cantrip_oracle as oracle;

/// "... of permanents you control": the power-up's permanent is controlled by Wonder Man's controller.
fn yours(q: &dyn Query, asker: &Asker, permanent: ObjectId) -> bool {
    q.controller(permanent) == asker.controller
}

/// "Each power-up ability of permanents you control can be activated an additional time" (CR 702.193a, 602.5b) is an
/// `ActivationAllowance`. "Put two +1/+1 counters on Wonder Man" is his own power-up. Flying is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[power_up::ability(
        cost("{5}{R}{R}"),
        effects::two_plus_one_counters_on_this,
        "Power-up \u{2014} {5}{R}{R}: Put two +1/+1 counters on Wonder Man. (Activate each power-up ability only . . . once? Reduce the cost by his mana cost if he entered this turn.)",
    )],
    activation_allowances: &[ActivationAllowance { abilities: LimitedAbilities::PowerUp, times: ActivationTimes::Additional(1), applies: yours }],
    ..oracle::WONDER_MAN_HOLLYWOOD_HERO
};
