use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// "Destroy all creatures with power ...": each creature's power is read as the mode is followed (CR 608.2h), and those that count are
/// destroyed at once (CR 701.8a). Entwined, the two modes are two events, one after the other (CR 702.42b).
fn destroy_all_by_power(g: &mut dyn Game, counts: impl Fn(i32) -> bool) {
    let doomed: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).power.is_some_and(&counts)).collect();
    g.destroy_all(&doomed);
}

fn destroy_small(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    destroy_all_by_power(g, |power| power <= 2);
    Ok(())
}

fn destroy_large(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    destroy_all_by_power(g, |power| power >= 3);
    Ok(())
}

static MODAL: ModalDef = entwine::modal(&[
    mode(destroy_small, "Destroy all creatures with power 2 or less."),
    mode(destroy_large, "Destroy all creatures with power 3 or greater."),
]);

/// "Entwine\u{2014}Sacrifice two lands." (CR 702.42a): the lands are sacrificed as the spell is cast (CR 601.2h).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(Cost::sacrifice(2, targets::filters::land))),
    labels: &["Cast without entwine (choose one)", "Entwine (sacrifice two lands, choose both)"],
    ..oracle::SOLAR_TIDE
};
