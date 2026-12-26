use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    skip_steps: &[SkipStep { applies: statics::each_player_skips_the_step, step: Step::Upkeep }],
    ..oracle::EON_HUB
};
