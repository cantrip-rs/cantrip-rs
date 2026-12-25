use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature has flying" (CR 603.8): the state trigger's condition, read through the layers (CR 613.1f) of the
/// creature itself.
fn this_has_flying(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).keywords.has(Keyword::Flying)
}

/// "it deals damage to each nonblue creature without flying equal to half the number of Islands you control, rounded down"
/// (CR 608.2c, 120.2, 107.1a): the Islands are counted as it resolves, under the Islands' controller (CR 603.10a, 109.5), and
/// it is dealt to all of the creatures at once. "Island" and "nonblue" are words of this creature's text (CR 612.1).
fn damage_each_nonblue_creature_without_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let island = g.words(item.object).subtype(Subtype::Island);
    let islands = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.controller(id) == item.controller && g.chars(id).has_subtype(island))
        .count() as u32;
    let n = islands / 2;
    let blue = g.words(item.object).color(Color::Blue);
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && !chars.keywords.has(Keyword::Flying) && !chars.colors.has(blue)
        })
        .map(|id| (item.object, Target::Object(id), n))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        state_triggered(
            this_has_flying,
            effects::sacrifice_self,
            "When this creature has flying, sacrifice it.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            damage_each_nonblue_creature_without_flying,
            "When this creature leaves the battlefield, it deals damage to each nonblue creature without flying equal to half the number of Islands you control, rounded down.",
        ),
    ],
    ..oracle::FLOODGATE
};
