use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// X plus 1, the size a power or toughness holds.
fn x_plus_one(x: u32) -> i32 {
    x as i32 + 1
}

/// "Until end of turn, target creature becomes a green and blue Fractal with base power and toughness each equal to X plus 1."
/// X as it was cast. With its target gone the spell does not resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = targets::object(g, item, 0);
    let colors = ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::Blue).0);
    let size = x_plus_one(item.x);
    effects::become_until_end_of_turn(g, item, creature.as_slice(), colors, Subtype::Fractal, size, size);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::FRACTALIZE
};

#[cfg(test)]
mod tests {
    #[test]
    fn x_plus_one_is_exact_past_the_old_widths() {
        assert_eq!(super::x_plus_one(0), 1);
        assert_eq!(super::x_plus_one(32766), 32767);
        assert_eq!(super::x_plus_one(32767), 32768);
        assert_eq!(super::x_plus_one(65535), 65536);
    }
}
