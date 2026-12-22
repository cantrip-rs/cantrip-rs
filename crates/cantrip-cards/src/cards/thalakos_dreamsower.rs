use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, tap target creature. That creature doesn't untap during its controller's
/// untap step for as long as this creature remains tapped" (CR 603.2, 701.26a, 611.2b). The tap-and-hold effect is the shared
/// helper; the card sets `may_not_untap` for "You may choose not to untap this creature during your untap step" (CR 502.3).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
        "Whenever this creature deals damage to an opponent, tap target creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped.",
    )
    .targets(&[targets::CREATURE])],
    may_not_untap: true,
    ..oracle::THALAKOS_DREAMSOWER
};
