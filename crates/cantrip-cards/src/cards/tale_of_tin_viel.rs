use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Chapter I: "Target creature you control gains indestructible for as long as you control this Saga." (CR 702.12, 611.2b): a
/// layer 6 grant on the uninterrupted `Duration::WhileSourceControlled` interval, so it ends when you stop controlling the Saga
/// (the Saga's sacrifice after III ends it too), and nothing is granted when the target is illegal (CR 608.2b).
fn indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(
        item.object,
        creature,
        EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])),
        Duration::WhileSourceControlled,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            indestructible,
            "I \u{2014} Target creature you control gains indestructible for as long as you control this Saga.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(
            2,
            effects::return_first_target_to_battlefield,
            "II \u{2014} Return target creature card from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        chapter(
            3,
            |g, item| effects::targets_gain(g, item, Keyword::Lifelink),
            "III \u{2014} Up to two target creatures you control each gain lifelink until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.between(0, 2)]),
    ],
    ..oracle::TALE_OF_TIN_VIEL
};
