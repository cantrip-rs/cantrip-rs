use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Destroy all artifacts and enchantments. For each permanent destroyed this way, its controller creates a 3/3 green
/// Centaur creature token." (CR 701.8a, 608.2c, 608.2h): each permanent once, however many of the types it has; one token
/// for each that was really destroyed (not an indestructible or regenerated one; a replacement that sends it elsewhere
/// still counts, the ruling), to whoever controlled it as it left, all created together after they are gone.
fn rampage(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Enchantment))
        .collect();
    let destroyed = g.destroy_all(&doomed);
    g.end_sentence();
    let token = g.card_id(&tokens::GREEN_CENTAUR);
    let centaurs: Vec<(CardId, PlayerId)> = destroyed.permanents().iter().map(|&gone| (token, g.controller(gone))).collect();
    g.create_tokens_together(&centaurs)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], rampage), ..oracle::RAMPAGE_OF_THE_CLANS };

pub static EXTRA: &[&CardDef] = &[&tokens::GREEN_CENTAUR];
