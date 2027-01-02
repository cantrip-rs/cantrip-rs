use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Nonland permanents your opponents control lose indestructible until end of turn. Destroy all nonland permanents."
/// (CR 611.2c, 702.12b, 701.8a): the permanents that lose it are those the opponents control as this resolves, and they have
/// lost it before anything is destroyed. A land that is also another type is a land.
fn exterminate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let nonland: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    instruction(g, |g| {
        for &id in &nonland {
            if opponents.contains(&g.controller(id)) {
                g.add_effect(item.object, id, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::EndOfTurn);
            }
        }
    });
    g.end_sentence();
    g.destroy_all(&nonland);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exterminate), ..oracle::EXTERMINATUS };
