mod math;
use math::V2Pool;

fn main() {
    // 1. Initialize a V2 Pool (e.g., ETH/USDC)
    // 10 ETH and 25,000 USDC implies a starting price of $2,500/ETH
    let mut pool = V2Pool {
        reserve_x: 10.0,
        reserve_y: 25000.0,
    };

    let initial_price = pool.get_price();
    println!("--- Initial Pool State ---");
    println!("Price: ${:.2} per ETH", initial_price);
    println!("Reserves: {:.2} ETH / {:.2} USDC", pool.reserve_x, pool.reserve_y);
    println!("Invariant (K): {:.0}\n", pool.get_k());

    // 2. Simulate a Small Trade (0.1 ETH)
    // This represents a standard user swap
    let small_swap_in = 0.1;
    let usdc_out_small = pool.swap_x_for_y(small_swap_in);
    
    println!("--- Trade 1: Small Swap (0.1 ETH) ---");
    println!("Trader sent: {:.2} ETH", small_swap_in);
    println!("Trader received: {:.2} USDC", usdc_out_small);
    println!("Execution Price: ${:.2}", usdc_out_small / small_swap_in);
    println!("New Pool Price: ${:.2}\n", pool.get_price());

    // 3. Simulate a Large Trade (5 ETH) 
    // This represents 50% of the remaining ETH in the pool
    // Note: The pool already has 10.1 ETH now from the previous trade
    let large_swap_in = 5.0;
    let current_price_before_large = pool.get_price();
    let usdc_out_large = pool.swap_x_for_y(large_swap_in);
    let execution_price_large = usdc_out_large / large_swap_in;
    
    // Calculate Slippage: The difference between market price and execution price
    let slippage = (1.0 - (execution_price_large / current_price_before_large)) * 100.0;

    println!("--- Trade 2: Large Swap (5.0 ETH) ---");
    println!("Trader sent: {:.2} ETH", large_swap_in);
    println!("Trader received: {:.2} USDC", usdc_out_large);
    println!("Market Price Before: ${:.2}", current_price_before_large);
    println!("Execution Price: ${:.2}", execution_price_large);
    println!("Slippage: {:.2}%", slippage);
    println!("New Pool Price: ${:.2}", pool.get_price());
}