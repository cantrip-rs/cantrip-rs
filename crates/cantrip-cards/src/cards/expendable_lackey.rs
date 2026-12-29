use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// A 1/1 blue Fish creature token with "This token can't be blocked." (CR 111.4, 509.1b).
pub static UNBLOCKABLE_FISH: CardDef = CardDef {
    text: "This token can't be blocked.",
    keywords: Keywords::of(&[Keyword::CantBeBlocked]),
    ..tokens::FISH
};

/// "Create a 1/1 blue Fish creature token with 'This token can't be blocked.'" (CR 111.1): one `UNBLOCKABLE_FISH` under the
/// activating player's control.
fn create_unblockable_fish(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &UNBLOCKABLE_FISH, 1)?;
    Ok(())
}

/// "{1}{U}, Exile this card from your graveyard: Create a 1/1 blue Fish creature token with 'This token can't be blocked.'
/// Activate only as a sorcery." An activated ability that functions only in its owner's graveyard (CR 113.6m); the exile is
/// a cost (CR 602.2), and sorcery speed (CR 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(EXILE_THIS),
        create_unblockable_fish,
        "{1}{U}, Exile this card from your graveyard: Create a 1/1 blue Fish creature token with \"This token can't be blocked.\" Activate only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::EXPENDABLE_LACKEY
};

pub static EXTRA: &[&CardDef] = &[&UNBLOCKABLE_FISH];
