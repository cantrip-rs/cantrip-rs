use cantrip_api::*;
use cantrip_mechanics::{effects, lands::sub, opponent_gains_life, statics};
use cantrip_oracle as oracle;

/// "An opponent gains 5 life" as the splice cost.
static AN_OPPONENT_GAINS_LIFE: pay::PayRule = opponent_gains_life::an_opponent_gains_life::<5>();

/// "If you control a Forest, each blocked creature gets +2/+2 until end of turn." (CR 509.1h, 611.2c): the Forest is looked for
/// as the text is carried out (CR 608.2c), and the creatures blocked then get it, whoever controls them.
fn roar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if statics::you_control_a::<{ sub(Subtype::Forest) }>(g, &g.item_asker(item, item.controller)) {
        effects::pump_creatures_where(g, item.object, |g, id| g.is_blocked(id), 2, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], roar),
    splice: Some(Splice::onto_arcane(part(&AN_OPPONENT_GAINS_LIFE, 1))),
    ..oracle::ROAR_OF_JUKAI
};
