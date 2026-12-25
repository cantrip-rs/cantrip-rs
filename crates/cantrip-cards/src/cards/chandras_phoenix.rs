use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "An opponent is dealt damage by a red instant or sorcery spell you control or by a red planeswalker you control" (CR 120.1, 603.2c):
/// asked of the source as it was when it dealt the damage. A red creature, an instant that is no spell, and an opponent's spell are
/// none of these; damage to an opponent's permanent is not damage to the opponent. "Red" is a word of this card's text (CR 612.2).
fn an_opponent_by_your_red_spell_or_planeswalker(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    let opponent = matches!(dealt.target, Target::Player(player) if q.state().opponents(me.controller).any(|other| other == player));
    if !opponent || dealt.controller != me.controller {
        return false;
    }
    let source = dealt.chars(q);
    let spell = source.spell && (source.is(CardType::Instant) || source.is(CardType::Sorcery));
    let planeswalker = !source.spell && source.is(CardType::Planeswalker);
    (spell || planeswalker) && q.damage_colors(dealt.source, source.colors).has(q.words(me.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(an_opponent_by_your_red_spell_or_planeswalker),
        effects::return_this_to_hand,
        "Whenever an opponent is dealt damage by a red instant or sorcery spell you control or by a red planeswalker you control, return this card from your graveyard to your hand.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::CHANDRAS_PHOENIX
};
