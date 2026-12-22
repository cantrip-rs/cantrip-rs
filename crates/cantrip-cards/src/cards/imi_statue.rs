use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "Players can't untap more than one artifact during their untap steps." (CR 502.3).
fn applies_to_every_player(_: &dyn Query, _: &Asker, _: PlayerId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    untap_limits: &[
        UntapLimit {
            applies: applies_to_every_player,
            permanents: filters::artifact,
            amount: 1,
        },
    ],
    ..oracle::IMI_STATUE
};
