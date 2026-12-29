use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Inklings can't attack you or planeswalkers you control" (CR 508.1c, 612.2): any player's Inkling.
fn inklings_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    !(q.chars(attacker).has_subtype(q.words(asker.source).subtype(Subtype::Inkling))
        && statics::attacks_you_or_your_planeswalker(q, asker, at))
}

/// "That attacking player creates a tapped 2/1 white and black Inkling creature token with flying that's attacking that opponent."
/// (CR 508.4, 506.2): the attacking player is the active player, who controls the token.
fn the_attacking_player_creates_an_inkling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let token = g.card_id(&tokens::INKLING_2_1);
    let attacking_player = g.state().turn.active;
    let opponent = PlayerId(item.data[1] as u8);
    g.create_tokens_attacking_each(token, attacking_player, true, &[EntersAttacking::exactly(Target::Player(opponent))])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[inklings_cant_attack_you],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_one_of_your_opponents),
        the_attacking_player_creates_an_inkling,
        "Whenever a player attacks one of your opponents, that attacking player creates a tapped 2/1 white and black Inkling creature token with flying that's attacking that opponent.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::COMBAT_CALLIGRAPHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];
