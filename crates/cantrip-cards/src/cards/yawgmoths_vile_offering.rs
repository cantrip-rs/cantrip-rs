use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

fn creature_or_planeswalker_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Creature, CardType::Planeswalker])
}

/// "Put up to one target creature or planeswalker card from a graveyard onto the battlefield under your control. Destroy up
/// to one target creature or planeswalker. Exile Yawgmoth's Vile Offering." (CR 115.6, 608.2b, 701.8a): each target is
/// checked on its own, and the spell exiles itself with no targets too; countered, it goes to the graveyard.
fn reanimate_destroy_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        g.put_onto_battlefield_by(card, item.controller, false, item.controller)?;
        g.end_sentence();
    }
    if let Some(permanent) = targets::object(g, item, 1) {
        g.destroy_all(&[permanent]);
        g.end_sentence();
    }
    g.exile_all(&[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            target(creature_or_planeswalker_card_in_a_graveyard).optional().labelled("Creature or planeswalker card to return"),
            targets::CREATURE_OR_PLANESWALKER.optional().labelled("Creature or planeswalker to destroy"),
        ],
        reanimate_destroy_and_exile,
    ),
    ..oracle::YAWGMOTHS_VILE_OFFERING
};
