use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{lands, permanents_with_subtype_you_control, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/2 green Spider creature token with reach, then each opponent loses 1 life for each Spider you control." (CR 111.1,
/// 119.3, 608.2c): the token is created first, then each opponent loses one life for each Spider the controller controls, counted as the
/// ability resolves; the Spider just made is among them.
fn create_spider_then_each_opponent_loses_1_per_spider(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIDER_1_2, 1)?;
    let spider = lands::word(g, item.object, lands::sub(Subtype::Spider));
    let spiders = permanents_with_subtype_you_control(g, item.controller, spider) as i32;
    g.each_opponent_loses_life(item.controller, spiders);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}{G}").and(exile_from_graveyard_of(1, filters::creature)),
        create_spider_then_each_opponent_loses_1_per_spider,
        "{3}{B}{G}, Exile a creature card from your graveyard: Create a 1/2 green Spider creature token with reach, then each opponent loses 1 life for each Spider you control.",
    )],
    ..oracle::ROTWIDOW_PACK
};

/// The 1/2 green Spider token the ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::SPIDER_1_2];
