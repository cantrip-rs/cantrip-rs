use cantrip_api::*;
use cantrip_mechanics::{library, select, statics};
use cantrip_oracle as oracle;

/// "Each legendary creature you control" (CR 205.4a, 613.4c), as the earlier layers made it.
fn your_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && so_far.supertypes.legendary
}

/// "Gets +1/+1 for each other legendary creature you control": every legendary creature you control but the one it applies to.
fn plus_one_for_each_other(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &mut Chars) {
    let others = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| id != affected && q.controller(id) == q.controller(source))
        .filter(|&&id| {
            let c = q.chars(id);
            c.is(CardType::Creature) && c.supertypes.legendary
        })
        .count() as i32;
    chars.power = chars.power.map(|v| v + others);
    chars.toughness = chars.toughness.map(|v| v + others);
}

/// "Look at the top X cards of your library. You may reveal a legendary creature card from among them and put it into your
/// hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4): X of 0 looks at nothing.
fn look_at_top_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, item.x as usize, select::LEGENDARY_CREATURE_CARD, true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability_for_each(
        Layer::PtModify,
        your_legendary_creatures,
        plus_one_for_each_other,
        "Each legendary creature you control gets +1/+1 for each other legendary creature you control.",
    )],
    abilities: &[ability(
        cost("{X}, {T}"),
        look_at_top_x,
        "{X}, {T}: Look at the top X cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::HEROES_PODIUM
};
