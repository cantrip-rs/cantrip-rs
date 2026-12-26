use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// The ability’s controller sacrifices this enchantment unless they pay {U} (CR 118.12, 701.21a).
fn upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{U}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, upkeep,
        "At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}.")],
    skip_steps: &[SkipStep { applies: statics::each_player_skips_the_step, step: Step::Untap }],
    ..oracle::STASIS
};
