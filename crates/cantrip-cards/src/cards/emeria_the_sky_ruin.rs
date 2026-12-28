use cantrip_api::*;
use cantrip_mechanics::{effects, mana, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control seven or more Plains" (CR 603.4, 205.3i): the intervening "if", asked as the ability would trigger and again
/// as it resolves; permanents with the land type Plains, the word read through Emeria's text (CR 612.2).
fn seven_or_more_plains(q: &dyn Query, asker: &Asker) -> bool {
    let plains = q.words(asker.source).subtype(Subtype::Plains);
    permanents_with_subtype_you_control(q, asker.controller, plains) >= 7
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_return_first_target_to_battlefield,
            "At the beginning of your upkeep, if you control seven or more Plains, you may return target creature card from your graveyard to the battlefield.",
        )
        .condition(seven_or_more_plains)
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
    ],
    ..oracle::EMERIA_THE_SKY_RUIN
};
