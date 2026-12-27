use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, targets};
use cantrip_oracle as oracle;

fn destroy_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = targets::legal_objects(g, item);
    let destroyed = g.destroy_all(&artifacts);
    if item.x < 5 {
        return Ok(());
    }
    g.end_sentence();
    let copies: Vec<(Copiable, PlayerId)> = destroyed.permanents().iter().map(|&artifact| (g.copiable_values(artifact), item.controller)).collect();
    copy::create_token_copies_with_haste_exiled_at_end_step(g, item, &copies, 0)
}

/// "Destroy up to X target artifacts" together, and with X 5 or more a copy of each one destroyed (CR 608.2c), as it last was on the
/// battlefield (CR 608.2h): none of one that was indestructible, regenerated or no longer a legal target. The tokens are created together; their
/// haste is not copiable.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT.between(0, TargetSpec::COUNTED)], destroy_and_copy),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::RED_SUNS_TWILIGHT
};
