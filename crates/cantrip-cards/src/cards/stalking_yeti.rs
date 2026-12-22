use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If it's on the battlefield, it deals damage equal to its power to target creature an opponent controls and that creature deals
/// damage equal to its power to this creature" (CR 120.3, 608.2h): neither deals any if this creature has left by the time the
/// ability resolves (the ruling of 2006-07-15), where Karplusan Yeti still would.
fn if_on_the_battlefield_bite_each_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) {
        return Ok(());
    }
    fight::this_and_first_target_bite_each_other(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            if_on_the_battlefield_bite_each_other,
            "When this creature enters, if it's on the battlefield, it deals damage equal to its power to target creature an opponent controls and that creature deals damage equal to its power to this creature.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        ability(
            cost("{2}{S}"),
            effects::return_this_to_hand,
            "{2}{S}: Return this creature to its owner's hand. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::STALKING_YETI
};
