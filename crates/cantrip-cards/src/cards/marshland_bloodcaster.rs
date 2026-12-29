use cantrip_api::*;
use cantrip_oracle as oracle;

/// "The next spell you cast this turn" (CR 611.2a): any spell the Bloodcaster's controller casts this turn, the first one of
/// them the alternative is for; a spell another player casts is not.
fn your_spell(_q: &dyn Query, asker: &Asker, _spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
}

/// "Rather than pay the mana cost of the next spell you cast this turn, you may pay life equal to that spell's mana value"
/// (CR 118.9, 611.2a): the effect gives the controller that alternative cost for the first spell they cast this turn, until
/// the turn ends or that spell is cast (`next_spell_alternative_this_turn`).
fn pay_life_for_the_next_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.next_spell_alternative_this_turn(item, item.controller, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP),
        pay_life_for_the_next_spell,
        "{1}{B}, {T}: Rather than pay the mana cost of the next spell you cast this turn, you may pay life equal to that spell's mana value.",
    )],
    lasting_spell_alternatives: &[SpellAlternative {
        text: "Rather than pay the mana cost of the next spell you cast this turn, you may pay life equal to that spell's mana value.",
        applies: your_spell,
        cost: InsteadOfManaCost::LifeForManaValue,
        flash: false,
        ..SpellAlternative::PLAIN
    }],
    ..oracle::MARSHLAND_BLOODCASTER
};
