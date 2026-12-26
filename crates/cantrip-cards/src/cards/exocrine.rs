use cantrip_api::*;
use cantrip_mechanics::{effects, ravenous};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Bio-plasmic Barrage \u{2014} When this creature enters, it deals X damage to each player and each other creature." X is the
/// creature's own X (CR 107.3m), read as the ability resolves; this creature itself is not dealt the damage.
fn bio_plasmic_barrage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    let source = item.object;
    effects::damage_each_creature_where_and_each_player(g, item, x, move |_, c| c != source);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Exocrine enters, if X is 5 or more, draw a card."),
        triggered(THIS_ENTERS, bio_plasmic_barrage, "Bio-plasmic Barrage \u{2014} When this creature enters, it deals X damage to each player and each other creature."),
    ],
    ..oracle::EXOCRINE
};
