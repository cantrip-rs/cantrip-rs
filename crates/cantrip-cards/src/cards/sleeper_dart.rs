use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this artifact enters, draw a card."),
        ability(
            TAP.and(SACRIFICE_THIS),
            effects::target_doesnt_untap_during_its_controllers_next_untap_step,
            "{T}, Sacrifice this artifact: Target creature doesn't untap during its controller's next untap step.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SLEEPER_DART
};
