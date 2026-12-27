use cantrip_api::*;
use cantrip_mechanics::{copy, effects, triggers};
use cantrip_oracle as oracle;

fn you_control_a_blue_permanent(q: &dyn Query, asker: &Asker) -> bool {
    let blue = q.words(asker.source).color(Color::Blue);
    q.permanents_of(asker.controller).iter().any(|&id| q.chars(id).colors.has(blue))
}

fn may_copy_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        copy::create_token_copy_of_it(g, item, |_, copy| copy)?;
    }
    Ok(())
}

/// Trample (CR 702.19), and an upkeep trigger with an intervening "if" (CR 603.4): a blue permanent, the Sergeant itself if something made it
/// blue, as the upkeep begins and again as the ability resolves. The copy is of this creature, as it last was if it has left (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        may_copy_this,
        "At the beginning of your upkeep, if you control a blue permanent, you may create a token that's a copy of this creature.",
    )
    .condition(you_control_a_blue_permanent)],
    ..oracle::MIRROR_SIGIL_SERGEANT
};
