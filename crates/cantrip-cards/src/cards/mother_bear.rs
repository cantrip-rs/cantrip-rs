use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 2/2 green Bear creature tokens." (CR 111.1): two `BEAR` tokens under the activating player's control.
fn two_bears(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BEAR, 2)?;
    Ok(())
}

/// "{3}{G}{G}, Exile this card from your graveyard: Create two 2/2 green Bear creature tokens. Activate only as a sorcery." An
/// activated ability that functions only in its owner's graveyard (CR 113.6m), `from` says so; exiling the card is a cost
/// (CR 602.2), so the card stays in exile even if the ability is countered (CR 701.6a). Sorcery speed (CR 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}{G}").and(EXILE_THIS),
        two_bears,
        "{3}{G}{G}, Exile this card from your graveyard: Create two 2/2 green Bear creature tokens. Activate only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::MOTHER_BEAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAR];
