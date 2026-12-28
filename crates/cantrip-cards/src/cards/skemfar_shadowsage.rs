use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_number_sharing_a_creature_type, triggers};
use cantrip_oracle as oracle;

/// "Each opponent loses X life, where X is the greatest number of creatures you control that have a creature type in common." (CR
/// 119.3, 608.2h): counted as the ability resolves, this creature included while you control it (the ruling).
fn each_opponent_loses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_number_sharing_a_creature_type(g, item.controller);
    g.each_opponent_loses_life(item.controller, x as i32);
    Ok(())
}

/// "You gain X life, where X is the greatest number of creatures you control that have a creature type in common." (CR 119.3)
fn you_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = greatest_number_sharing_a_creature_type(g, item.controller);
    effects::gain_life(g, item, x as i32)
}

static MODAL: ModalDef = modes(&[
    mode(each_opponent_loses, "Each opponent loses X life, where X is the greatest number of creatures you control that have a creature type in common."),
    mode(you_gain, "You gain X life, where X is the greatest number of creatures you control that have a creature type in common."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Each opponent loses X life, where X is the greatest number of creatures you control that have a creature type in common.\n\u{2022} You gain X life, where X is the greatest number of creatures you control that have a creature type in common.",
    )],
    ..oracle::SKEMFAR_SHADOWSAGE
};
