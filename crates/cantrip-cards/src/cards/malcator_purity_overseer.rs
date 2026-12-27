use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If three or more artifacts entered the battlefield under your control this turn" (CR 603.4, 603.6a): each artifact counted as it
/// entered, under the controller it entered under, whatever has happened to it since, so one that left the battlefield still counts,
/// and one that entered on an earlier turn or under an opponent's control does not.
fn three_or_more_artifacts_entered_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().entered().filter(|e| e.controller == asker.controller && e.is(CardType::Artifact)).count() >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_phyrexian_golems::<1>,
            "When Malcator enters, create a 3/3 colorless Phyrexian Golem artifact creature token.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            tokens::create_phyrexian_golems::<1>,
            "At the beginning of your end step, if three or more artifacts entered the battlefield under your control this turn, create a 3/3 colorless Phyrexian Golem artifact creature token.",
        )
        .condition(three_or_more_artifacts_entered_this_turn),
    ],
    ..oracle::MALCATOR_PURITY_OVERSEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
