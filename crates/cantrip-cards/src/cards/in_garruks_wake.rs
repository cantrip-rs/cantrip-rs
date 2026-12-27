use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all creatures you don't control and all planeswalkers you don't control." (CR 701.8a): all of them at once.
fn wake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            g.controller(id) != item.controller && (chars.is(CardType::Creature) || chars.is(CardType::Planeswalker))
        })
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], wake), ..oracle::IN_GARRUKS_WAKE };
