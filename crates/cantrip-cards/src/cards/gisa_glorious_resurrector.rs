use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "Put all creature cards exiled with Gisa onto the battlefield under your control. They gain decayed." (CR 607.2a, 702.147a):
/// the cards enter all at once, so each sees the others enter (CR 603.6a), and the permanents that entered then gain decayed for
/// as long as they stay. A card another effect exiled is not among them.
fn put_creatures_exiled_with_gisa(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> =
        g.exiled_with(g.linked(item)).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).map(|id| (id, item.controller)).collect();
    let returned = g.put_all_onto_battlefield(&cards)?;
    instruction(g, |g| {
        for creature in returned {
            g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Decayed])), Duration::Indefinite);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        put_creatures_exiled_with_gisa,
        "At the beginning of your upkeep, put all creature cards exiled with Gisa onto the battlefield under your control. They gain decayed. (A creature with decayed can't block. When it attacks, sacrifice it at end of combat.)",
    )],
    // "If a creature an opponent controls would die, exile it instead." (CR 614.1a): exiled with Gisa, which the upkeep ability
    // refers to (CR 607.2b).
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        replacements::opponents_creature_would_die,
        replacements::exile_instead_linked_apply,
        "exiles a creature an opponent controls instead of letting it die",
    )],
    ..oracle::GISA_GLORIOUS_RESURRECTOR
};
