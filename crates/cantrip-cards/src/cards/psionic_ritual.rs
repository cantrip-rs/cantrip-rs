use cantrip_api::*;
use cantrip_mechanics::{copy, lands, replicate, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Exile target instant or sorcery card from a graveyard and copy it. You may cast the copy without paying its mana cost."
/// "Exile Psionic Ritual." (CR 608.2g, 707.12, 608.2c): a copy of Psionic Ritual exiles itself and ceases to exist.
fn ritual(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::exile_first_target_and_may_cast_a_copy_without_paying(g, item)?;
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

/// "Replicate—Tap an untapped Horror you control." (CR 702.56a): paid any number of times, each with another Horror; not the
/// {T} symbol, so one that came under its controller's control this turn counts (CR 302.6).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_A_GRAVEYARD], ritual),
    kicker: Some(Kicker {
        cost: ManaCost::ZERO,
        extra: Some(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Horror) }>)),
        multi: true,
        waterbend: false,
    }),
    abilities: &[replicate::trigger("Replicate\u{2014}Tap an untapped Horror you control. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)")],
    ..oracle::PSIONIC_RITUAL
};
