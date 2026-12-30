use cantrip_api::*;
use cantrip_mechanics::{lands, permanents_with_subtype_you_control, targets, tokens, triggers, you_have_delirium};
use cantrip_oracle as oracle;

/// "Create three 1/2 green Spider creature tokens with reach" (CR 111.1, 702.17): three `SPIDER_1_2` under the controller's control.
fn create_three_spiders_with_reach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIDER_1_2, 3)?;
    Ok(())
}

/// "Target opponent loses 1 life for each Spider you control" (CR 119.3, 608.2h): the Spiders are counted as the ability resolves,
/// Ishkanah among them; with no legal target the ability does nothing (CR 608.2b).
fn target_opponent_loses_1_life_for_each_spider_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spider = lands::word(g, item.object, lands::sub(Subtype::Spider));
    let spiders = permanents_with_subtype_you_control(g, item.controller, spider) as i32;
    if let Some(player) = targets::player(g, item, 0) {
        g.lose_life(player, spiders);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_three_spiders_with_reach,
            "Delirium \u{2014} When Ishkanah enters, if there are four or more card types among cards in your graveyard, create three 1/2 green Spider creature tokens with reach.",
        )
        .condition(you_have_delirium),
        ability(
            cost("{6}{B}"),
            target_opponent_loses_1_life_for_each_spider_you_control,
            "{6}{B}: Target opponent loses 1 life for each Spider you control.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::ISHKANAH_GRAFWIDOW
};

/// The 1/2 green Spider token with reach that the delirium ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::SPIDER_1_2];
