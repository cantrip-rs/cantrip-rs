use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to three target creatures gain flying until end of turn" (CR 611.2a, 601.2c): every target still legal as the spell
/// resolves (CR 608.2b), granted as one instruction. Zero targets is a legal cast that does nothing.
pub static PIXIE_DUST: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 3)], |g, item| effects::targets_gain(g, item, Keyword::Flying)),
    ..oracle::PIXIE_DUST
};

/// The opponents of `controller` dealt combat damage this turn by any source (CR 510.2), each counted once however many times it was
/// dealt damage.
fn opponents_dealt_combat_damage_this_turn(g: &dyn Game, controller: PlayerId) -> u32 {
    g.state().opponents_ever(controller).filter(|&opponent| {
        g.history().damage_dealt().any(|d| d.combat && matches!(d.target, Target::Player(p) if p == opponent))
    }).count() as u32
}

/// "When this creature enters, draw cards equal to the number of opponents who were dealt combat damage this turn" (CR 603.2, 121.1):
/// the number is counted as the trigger resolves, and nothing is drawn for none.
fn draw_per_opponent_dealt_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = opponents_dealt_combat_damage_this_turn(g, item.controller);
    g.draw(item.controller, n);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        draw_per_opponent_dealt_combat_damage,
        "When this creature enters, draw cards equal to the number of opponents who were dealt combat damage this turn.",
    )],
    adventure: Some(&PIXIE_DUST),
    ..oracle::MOONSHAE_PIXIE
};

pub static EXTRA: &[&CardDef] = &[&PIXIE_DUST];
