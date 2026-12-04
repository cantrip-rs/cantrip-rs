use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player loses 2 life and you gain 2 life" (CR 119.3, 608.2c): the opponent who cast the spell (the trigger's subject)
/// loses the life, then the ability's controller gains it whether or not the loss happened. It resolves before the spell that
/// caused it to trigger (the 2016-09-20 ruling).
fn drain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    g.lose_life(player, 2);
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
        drain_2,
        "Whenever an opponent casts a noncreature spell, that player loses 2 life and you gain 2 life.",
    )],
    ..oracle::KAMBAL_CONSUL_OF_ALLOCATION
};
