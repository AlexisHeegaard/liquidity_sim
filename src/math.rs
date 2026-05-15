/// simulator engine 

// V2Pool struct
//define the state of the liquidity pool, with reserves of the 2 assets currently held in the smart contract
pub struct V2Pool {
    pub reserve_x: f64, // e.g., ETH
    pub reserve_y: f64, // e.g., USDC
}

//calculate the product of the 2 reserves, x*y=k, constant product invariant
//k must remain constant/unchanged during a trade, represents the total pool of liquidity
//if a trader adds more token X, the amount of token Y must decrease proportionally so that the product is still equal k
impl V2Pool {
    /// Calculates the 'k' constant
    pub fn get_k(&self) -> f64 {
        self.reserve_x * self.reserve_y
    }

    /// Returns the current price of X in terms of Y (y/x)
    //price discovery, in AMM there is no order book, price is simply the ratio of reserve
    pub fn get_price(&self) -> f64 {
        self.reserve_y / self.reserve_x
    }

    /// Simulates a swap: Adding some amount of X and calculating how much Y comes out
    /// Formula: (x + delta_x) * (y - delta_y) = k
    //swap logic
    pub fn swap_x_for_y(&mut self, amount_x_in: f64) -> f64 {
        let k = self.get_k();
        let new_reserve_x = self.reserve_x + amount_x_in;
        let new_reserve_y = k / new_reserve_x;
        
        let amount_y_out = self.reserve_y - new_reserve_y;
        
        // Update pool state
        self.reserve_x = new_reserve_x;
        self.reserve_y = new_reserve_y;
        
        amount_y_out
    }
}