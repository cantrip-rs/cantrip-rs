use cantrip_api::*;
use cantrip_mechanics::protection::from_everything_apply;
use cantrip_oracle as oracle;

/// "Commanders you control" (CR 903.3d): every permanent under this creature's controller that is a commander, whoever owns it and
/// whatever its card types.
fn commanders_you_control(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    view.state().obj(affected).commander && view.controller(affected) == view.controller(source)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        commanders_you_control,
        from_everything_apply,
        "Aegis of the Emperor — Commanders you control have protection from everything.",
    )],
    ..oracle::VEXILUS_PRAETOR
};
