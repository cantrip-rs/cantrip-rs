using Cantrip.Cards.Model;
using Xunit;

namespace Cantrip.Cards.Tests;

/// <summary>Monocolored hybrid symbols in the printed cost model (CR 107.4e, 202.2d, 202.3f).</summary>
public sealed class ManaCostTests
{
    /// <summary>
    /// Kin-Tree Severance's {2/W}{2/B}{2/G}: mana value 6, white, black and green, and written back as printed. Paid with
    /// mana of any type each symbol is one mana (its colored half).
    /// </summary>
    [Fact]
    public void MonocoloredHybridCountsTwoAndIsItsColor()
    {
        ManaCost cost = ManaCost.Parse("{2/W}{2/B}{2/G}");

        Assert.Equal(6, cost.ManaValue);
        Assert.Equal([ManaColor.White, ManaColor.Black, ManaColor.Green], cost.Colors);
        Assert.Equal("{2/W}{2/B}{2/G}", cost.ToString());
        Assert.All(cost.Hybrid, symbol => Assert.Equal(2, symbol.GenericCost));
        Assert.Equal(3, cost.AnyType().ManaValue);
        Assert.True(cost.Hybrid[0].Accepts(ManaColor.White));
        Assert.False(cost.Hybrid[0].Accepts(ManaColor.Blue));
    }

    /// <summary>
    /// Icehide Golem's {S} (CR 107.4h): mana value 1, no color, a cost and not a free one, no generic mana for a reduction to
    /// take off, and still a snow symbol when mana of any type may pay it.
    /// </summary>
    [Fact]
    public void SnowIsOneManaOfNoColor()
    {
        ManaCost cost = ManaCost.Parse("{1}{S}{S}{G}");

        Assert.Equal(4, cost.ManaValue);
        Assert.Equal(2, cost.Snow);
        Assert.Equal([ManaColor.Green], cost.Colors);
        Assert.Equal("{1}{G}{S}{S}", cost.ToString());
        Assert.False(ManaCost.Parse("{S}").IsFree);
        Assert.Equal("{S}{S}", ManaCost.Parse("{3}{S}{S}").LessGeneric(5).ToString());
        Assert.Equal(2, cost.AnyType().Snow);
    }

    /// <summary>{C/W}: one colorless mana or one white pays it; mana value 1, white.</summary>
    [Fact]
    public void ColorlessHybridIsPaidWithColorlessOrItsColor()
    {
        ManaCost cost = ManaCost.Parse("{1}{C/W}");

        Assert.Equal(2, cost.ManaValue);
        Assert.Equal([ManaColor.White], cost.Colors);
        Assert.Equal("{1}{C/W}", cost.ToString());
        Assert.True(cost.Hybrid[0].PaidWithColorless);
        Assert.Null(cost.Hybrid[0].GenericCost);
    }

    /// <summary>
    /// Tamiyo, Compleated Sage's {2}{G}{G/U/P}{U} (CR 107.4f): the hybrid Phyrexian symbol is paid with one green or one blue
    /// mana or 2 life, counts 1 toward the mana value (CR 202.3g) and is both its colors; written back as printed, and kept
    /// with its life way when mana of any type may pay it.
    /// </summary>
    [Fact]
    public void HybridPhyrexianIsEitherColorOrTwoLife()
    {
        ManaCost cost = ManaCost.Parse("{2}{G}{G/U/P}{U}");

        Assert.Equal(5, cost.ManaValue);
        Assert.Equal([ManaColor.Blue, ManaColor.Green], cost.Colors);
        Assert.Equal("{2}{G}{U}{G/U/P}", cost.ToString());
        ManaSymbol symbol = Assert.Single(cost.Hybrid);
        Assert.Equal(ManaSymbol.HybridPhyrexian(ManaColor.Green, ManaColor.Blue), symbol);
        Assert.NotEqual(ManaSymbol.Hybrid(ManaColor.Green, ManaColor.Blue), symbol);
        Assert.Equal(2, symbol.LifeCost);
        Assert.True(symbol.Accepts(ManaColor.Green));
        Assert.True(symbol.Accepts(ManaColor.Blue));
        Assert.False(symbol.Accepts(ManaColor.Red));
        Assert.Equal(2, Assert.Single(cost.AnyType().Hybrid).LifeCost);
        Assert.Throws<ManaCostFormatException>(() => ManaCost.Parse("{G/G/P}"));
    }
}
