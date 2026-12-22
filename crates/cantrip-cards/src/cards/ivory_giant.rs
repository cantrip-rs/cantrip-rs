use cantrip_api::*;
use cantrip_mechanics::{suspend, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, tap all nonwhite creatures." (CR 603.1, 701.26a). Every creature on the battlefield that is not
/// white is tapped, whoever controls it, and the ability chooses no target. Ivory Giant is white, so it taps nothing but the
/// others.
fn tap_all_nonwhite_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonwhite = {
        let q: &dyn Query = g;
        q.state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| {
                !(q.chars(id).colors.has(q.words(item.object).color(Color::White)))
                    && q.chars(id).is(CardType::Creature)
            })
            .collect::<Vec<ObjectId>>()
    };
    g.tap_together(&nonwhite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{W}"), "Suspend 5\u{2014}{W}"),
        triggered(THIS_ENTERS, tap_all_nonwhite_creatures, "When this creature enters, tap all nonwhite creatures."),
    ],
    suspend: Some(SuspendDef { count: 5, cost: mana("{W}") }),
    ..oracle::IVORY_GIANT
};
